mod api;

use clap::{Parser, Subcommand};
use colored::Colorize;

#[derive(Parser)]
#[command(
    name = "jmail",
    version,
    about = "CLI for browsing jmail.world — the Epstein email archive"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Search emails by keyword
    Search {
        /// Search query
        query: String,
        #[arg(short, long, default_value = "1")]
        page: u32,
        #[arg(short, long, default_value = "10")]
        limit: u32,
        /// Mail account source: all, gmail, yahoo
        #[arg(short, long)]
        source: Option<String>,
        /// Only emails on or after this date (YYYY-MM-DD)
        #[arg(long)]
        after: Option<String>,
        /// Only emails on or before this date (YYYY-MM-DD)
        #[arg(long)]
        before: Option<String>,
    },
    /// Read a full email thread
    Thread {
        /// Document ID (e.g. EFTA01797046)
        doc_id: String,
    },
    /// Search for people/contacts
    People {
        /// Name to search for
        query: String,
    },
    /// Browse emails from a specific person
    Person {
        /// Person slug (e.g. elon-musk)
        slug: String,
        #[arg(short, long, default_value = "1")]
        page: u32,
        #[arg(short, long, default_value = "10")]
        limit: u32,
    },
    /// Show archive statistics
    Stats,
    /// Search photos by description
    Photos {
        /// Search query (omit to list recent)
        query: Option<String>,
    },
    /// Download a photo by ID
    Photo {
        /// Photo ID (e.g. EFTA00000050-0.png)
        id: String,
        /// Output file path (defaults to photo ID)
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Search documents (JDrive)
    Docs {
        /// Search query (omit to list initial documents)
        query: Option<String>,
        #[arg(short, long, default_value = "20")]
        limit: u32,
        /// List documents from the new release only
        #[arg(long)]
        new: bool,
    },
    /// Semantic search across all content (emails, documents, photos)
    Ask {
        /// Natural language query
        query: String,
        #[arg(short, long, default_value = "10")]
        limit: u32,
    },
    /// Search flight logs
    Flights {
        /// Search query (e.g. passenger name, airport code)
        query: Option<String>,
        #[arg(short, long, default_value = "20")]
        limit: u32,
        #[arg(short, long, default_value = "0")]
        offset: u32,
    },
    /// Show top flight passengers
    Passengers,
    /// Search Amazon orders
    Jamazon {
        /// Search query (omit to list recent orders)
        query: Option<String>,
        #[arg(short, long, default_value = "20")]
        limit: u32,
    },
    /// List iMessage conversations or read one by slug
    Messages {
        /// Person slug to read messages (omit to list conversations)
        slug: Option<String>,
        /// Search message text
        #[arg(long, conflicts_with_all = ["slug", "starred"])]
        search: Option<String>,
        /// List starred messages
        #[arg(long, conflicts_with_all = ["slug", "search"])]
        starred: bool,
        /// Maximum matches for --search or --starred
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },
    /// List topic taxonomy categories and subtopics
    Topics,
    /// Browse emails in a taxonomy topic (use `jmail topics` for IDs)
    Topic {
        /// Topic or subtopic ID
        id: String,
        #[arg(short, long, default_value = "1")]
        page: u32,
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },
    /// List attachments in an email thread
    Attachments {
        /// Document/thread ID
        doc_id: String,
    },
    /// Download an attachment by ID
    Attachment {
        /// Attachment ID
        id: String,
        /// Output file path (defaults to the server-provided filename)
        #[arg(short, long)]
        output: Option<String>,
    },
}

#[tokio::main]
async fn main() {
    // Behave like a normal Unix filter when piped into `head`.
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    let cli = Cli::parse();
    let client = api::Client::new();

    let result = match cli.command {
        Commands::Search {
            query,
            page,
            limit,
            source,
            after,
            before,
        } => {
            cmd_search(
                &client,
                &query,
                page,
                limit,
                source.as_deref(),
                after.as_deref(),
                before.as_deref(),
            )
            .await
        }
        Commands::Thread { doc_id } => cmd_thread(&client, &doc_id).await,
        Commands::People { query } => cmd_people(&client, &query).await,
        Commands::Person { slug, page, limit } => cmd_person(&client, &slug, page, limit).await,
        Commands::Stats => cmd_stats(&client).await,
        Commands::Photos { query } => cmd_photos(&client, query.as_deref()).await,
        Commands::Photo { id, output } => cmd_photo(&client, &id, output.as_deref()).await,
        Commands::Docs { query, limit, new } => {
            cmd_docs(&client, query.as_deref(), limit, new).await
        }
        Commands::Ask { query, limit } => cmd_ask(&client, &query, limit).await,
        Commands::Flights {
            query,
            limit,
            offset,
        } => cmd_flights(&client, query.as_deref(), limit, offset).await,
        Commands::Passengers => cmd_passengers(&client).await,
        Commands::Jamazon { query, limit } => cmd_jamazon(&client, query.as_deref(), limit).await,
        Commands::Messages {
            slug,
            search,
            starred,
            limit,
        } => cmd_messages(&client, slug.as_deref(), search.as_deref(), starred, limit).await,
        Commands::Topics => cmd_topics(&client).await,
        Commands::Topic { id, page, limit } => cmd_topic(&client, &id, page, limit).await,
        Commands::Attachments { doc_id } => cmd_attachments(&client, &doc_id).await,
        Commands::Attachment { id, output } => {
            cmd_attachment(&client, &id, output.as_deref()).await
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

async fn cmd_search(
    client: &api::Client,
    query: &str,
    page: u32,
    limit: u32,
    source: Option<&str>,
    after: Option<&str>,
    before: Option<&str>,
) -> Result<(), String> {
    if let Some(source) = source
        && !matches!(source, "all" | "gmail" | "yahoo")
    {
        return Err(format!(
            "invalid source {source:?} (expected all, gmail, or yahoo)"
        ));
    }
    let result = client
        .search_emails(query, page, limit, source, after, before)
        .await?;
    if result.results.is_empty() {
        println!("No results found for \"{}\"", query);
        return Ok(());
    }
    println!(
        "Results for \"{}\" — page {}/{} ({} total)\n",
        query, result.page, result.total_pages, result.total
    );
    for r in &result.results {
        print_thread_summary(&r.thread, r.matched_email.as_ref());
    }
    Ok(())
}

async fn cmd_thread(client: &api::Client, doc_id: &str) -> Result<(), String> {
    let result = client.get_thread(doc_id).await?;
    let thread = &result.thread;
    println!(
        "{}\n",
        thread.subject.as_deref().unwrap_or("(no subject)").bold()
    );
    if result.has_redactions == Some(true) {
        println!("{}", "[Contains redacted content]".red());
        println!();
    }
    for msg in &thread.messages {
        let sender = msg.sender_name.as_deref().unwrap_or("Unknown");
        let date = msg.formatted_date.as_deref().unwrap_or("");
        let time = msg.formatted_time.as_deref().unwrap_or("");

        let sender_display = if msg.is_from_epstein == Some(true) {
            sender.red().bold()
        } else {
            sender.cyan()
        };

        println!("{} — {} {}", sender_display, date.dimmed(), time.dimmed());

        if let Some(to) = &msg.to_recipients
            && !to.is_empty()
        {
            println!("  To: {}", to.join(", ").dimmed());
        }
        if let Some(cc) = &msg.cc_recipients
            && !cc.is_empty()
        {
            println!("  Cc: {}", cc.join(", ").dimmed());
        }

        if msg.is_redacted == Some(true) {
            println!("  {}", "[REDACTED]".red());
        }

        if let Some(n) = msg.attachments
            && n > 0
        {
            println!("  Attachments: {} (use `jmail attachments {doc_id}`)", n);
        }

        println!();
        let body = msg.content_markdown.as_deref().unwrap_or("[no content]");
        let wrapped = textwrap::fill(body, 80);
        println!("{}", wrapped);
        println!("{}", "─".repeat(80).dimmed());
    }
    Ok(())
}

async fn cmd_people(client: &api::Client, query: &str) -> Result<(), String> {
    let result = client.search_people(query).await?;
    if result.contacts.is_empty() {
        println!("No contacts found for \"{}\"", query);
        return Ok(());
    }
    println!("Contacts matching \"{}\":\n", query);
    for c in &result.contacts {
        println!(
            "  {} ({} emails) — {}",
            c.name.cyan(),
            c.email_count,
            c.id.dimmed()
        );
    }
    Ok(())
}

async fn cmd_person(client: &api::Client, slug: &str, page: u32, limit: u32) -> Result<(), String> {
    let query = format!("from:\"{}\"", slug.replace('-', " "));
    let result = client
        .search_emails(&query, page, limit, None, None, None)
        .await?;
    if result.results.is_empty() {
        println!("No emails found for person \"{}\"", slug);
        return Ok(());
    }
    println!(
        "Emails involving {} — page {}/{} ({} total)\n",
        slug.cyan(),
        result.page,
        result.total_pages,
        result.total
    );
    for r in &result.results {
        print_thread_summary(&r.thread, r.matched_email.as_ref());
    }
    Ok(())
}

async fn cmd_stats(client: &api::Client) -> Result<(), String> {
    let stats = client.get_stats().await?;
    println!("{}", "Jmail Archive Stats".bold());
    println!("  Inbox:        {}", stats.inbox);
    println!("  Sent:         {}", stats.sent);
    println!("  Starred:      {}", stats.starred);
    println!("  Unredactions: {}", stats.unredactions);
    Ok(())
}

async fn cmd_photos(client: &api::Client, query: Option<&str>) -> Result<(), String> {
    match query {
        Some(q) => {
            let result = client.search_photos(q).await?;
            if result.photos.is_empty() {
                println!("No photos found for \"{}\"", q);
                return Ok(());
            }
            println!(
                "Photos matching \"{}\" ({} results):\n",
                q,
                result.photos.len()
            );
            for p in &result.photos {
                let dims = match (p.width, p.height) {
                    (Some(w), Some(h)) => format!("{}x{}", w, h),
                    _ => String::new(),
                };
                println!("  {} {}", p.id.cyan(), dims.dimmed());
                if let Some(desc) = &p.description {
                    let short: String = desc
                        .lines()
                        .next()
                        .unwrap_or("")
                        .chars()
                        .take(100)
                        .collect();
                    println!("  {}", short.dimmed());
                }
                if let Some(names) = &p.person_names
                    && !names.is_empty()
                {
                    println!("  People: {}", names.join(", ").yellow());
                }
                println!("  {}", client.photo_url(&p.id).dimmed());
                println!();
            }
        }
        None => {
            let result = client.list_photos().await?;
            println!("Photos in archive ({} total):\n", result.photos.len());
            for p in result.photos.iter().take(20) {
                let dims = match (p.width, p.height) {
                    (Some(w), Some(h)) => format!("{}x{}", w, h),
                    _ => String::new(),
                };
                let src = p.source.as_deref().unwrap_or("");
                println!("  {} {} [{}]", p.id.cyan(), dims.dimmed(), src.dimmed());
            }
            if result.photos.len() > 20 {
                println!(
                    "\n  ... and {} more. Use `jmail photos <query>` to search.",
                    result.photos.len() - 20
                );
            }
        }
    }
    Ok(())
}

async fn cmd_photo(client: &api::Client, id: &str, output: Option<&str>) -> Result<(), String> {
    let url = client.photo_url(id);
    let out_path = output.unwrap_or(id);

    println!("Downloading {} ...", id.cyan());
    let bytes = client.download_photo(&url).await?;
    std::fs::write(out_path, &bytes).map_err(|e| format!("writing {}: {e}", out_path))?;
    println!("Saved to {} ({} bytes)", out_path.bold(), bytes.len());
    Ok(())
}

async fn cmd_docs(
    client: &api::Client,
    query: Option<&str>,
    limit: u32,
    new: bool,
) -> Result<(), String> {
    match query {
        Some(q) => {
            if new {
                return Err("--new cannot be combined with a search query".into());
            }
            let result = client.search_documents(q, limit, None).await?;
            if result.results.is_empty() {
                println!("No documents found for \"{}\"", q);
                return Ok(());
            }
            println!("Documents matching \"{}\":\n", q);
            for doc in &result.results {
                print_document(doc);
            }
            if result.has_more == Some(true) {
                println!("  {}", "(more results available)".dimmed());
            }
        }
        None => {
            let result = if new {
                client.list_new_documents().await?
            } else {
                client.list_documents().await?
            };
            let total = result
                .total_count
                .map(|t| format!(" of {t}"))
                .unwrap_or_default();
            let label = if new {
                "New-release documents"
            } else {
                "Documents"
            };
            println!("{} ({} loaded{}):\n", label, result.documents.len(), total);
            let limit = limit as usize;
            for doc in result.documents.iter().take(limit) {
                print_document(doc);
            }
            if result.documents.len() > limit {
                println!(
                    "\n  ... and {} more. Use `jmail docs <query>` to search.",
                    result.documents.len() - limit
                );
            }
        }
    }
    Ok(())
}

async fn cmd_ask(client: &api::Client, query: &str, limit: u32) -> Result<(), String> {
    let result = client.semantic_search(query, limit).await?;
    if result.results.is_empty() {
        println!("No results for \"{}\"", query);
        return Ok(());
    }
    println!("Semantic search: \"{}\"\n", query);
    for hit in &result.results {
        let source = hit.source.as_deref().unwrap_or("unknown");
        let doc_id = hit.doc_id.as_deref().unwrap_or(&hit.id);
        let severity = hit.doc_severity_score.unwrap_or(0);
        let relevance = hit.doc_investigative_relevance.as_deref().unwrap_or("");

        let severity_color = match severity {
            1..=3 => format!("severity:{severity}").dimmed(),
            4..=6 => format!("severity:{severity}").yellow(),
            7..=10 => format!("severity:{severity}").red(),
            _ => format!("severity:{severity}").dimmed(),
        };

        println!(
            "  [{}] {} {} {}",
            source.cyan(),
            doc_id.bold(),
            severity_color,
            relevance.dimmed()
        );

        if let Some(title) = &hit.doc_title {
            let short: String = title.chars().take(100).collect();
            println!("  {}", short);
        }
        if let Some(desc) = &hit.doc_description {
            let short: String = desc.chars().take(120).collect();
            println!("  {}", short.dimmed());
        }
        if let Some(doc_type) = &hit.doc_document_type {
            println!("  type: {}", doc_type.dimmed());
        }
        println!();
    }
    Ok(())
}

async fn cmd_flights(
    client: &api::Client,
    query: Option<&str>,
    limit: u32,
    offset: u32,
) -> Result<(), String> {
    let q = query.unwrap_or("");
    let flights = client.search_flights(q, limit, offset).await?;
    if flights.is_empty() {
        if q.is_empty() {
            println!("No flights found.");
        } else {
            println!("No flights found for \"{}\"", q);
        }
        return Ok(());
    }
    if q.is_empty() {
        println!(
            "Flight logs (offset {}, showing {}):\n",
            offset,
            flights.len()
        );
    } else {
        println!(
            "Flights matching \"{}\" (offset {}, showing {}):\n",
            q,
            offset,
            flights.len()
        );
    }
    for f in &flights {
        print_flight(f);
    }
    Ok(())
}

async fn cmd_passengers(client: &api::Client) -> Result<(), String> {
    let passengers = client.get_top_passengers().await?;
    println!("{}\n", "Top Flight Passengers".bold());
    for (i, p) in passengers.iter().enumerate() {
        println!(
            "  {:>2}. {} ({} flights)",
            i + 1,
            p.name.cyan(),
            p.flight_count
        );
    }
    Ok(())
}

async fn cmd_jamazon(client: &api::Client, query: Option<&str>, limit: u32) -> Result<(), String> {
    let q = query.unwrap_or("");
    let orders = client.search_orders(q, limit).await?;
    if orders.is_empty() {
        if q.is_empty() {
            println!("No orders found.");
        } else {
            println!("No orders found for \"{}\"", q);
        }
        return Ok(());
    }
    if q.is_empty() {
        println!("Amazon orders ({} shown):\n", orders.len());
    } else {
        println!("Orders matching \"{}\" ({} results):\n", q, orders.len());
    }
    for order in &orders {
        print_order(order);
    }
    Ok(())
}

async fn cmd_messages(
    client: &api::Client,
    slug: Option<&str>,
    search: Option<&str>,
    starred: bool,
    limit: usize,
) -> Result<(), String> {
    if let Some(query) = search {
        let result = client.search_imessages(query).await?;
        if result.messages.is_empty() {
            println!("No messages found for \"{}\"", query);
            return Ok(());
        }
        println!(
            "Messages matching \"{}\" ({} total, showing {}):\n",
            query,
            result.messages.len(),
            result.messages.len().min(limit)
        );
        for msg in result.messages.iter().take(limit) {
            let who = if msg.message_sender.as_deref() == Some("me") {
                "Epstein".red().bold().to_string()
            } else {
                msg.conversation_name.cyan().to_string()
            };
            println!(
                "  {} {} [{}]",
                who,
                msg.message_time.as_deref().unwrap_or("").dimmed(),
                msg.conversation_slug.dimmed()
            );
            let text = msg.message_text.as_deref().unwrap_or("[no content]");
            for line in textwrap::fill(text, 72).lines() {
                println!("    {}", line);
            }
            println!();
        }
    } else if starred {
        let result = client.get_starred_imessages().await?;
        if result.messages.is_empty() {
            println!("No starred messages found.");
            return Ok(());
        }
        println!(
            "{} ({} total, showing {}):\n",
            "Starred iMessages".bold(),
            result.messages.len(),
            result.messages.len().min(limit)
        );
        for msg in result.messages.iter().take(limit) {
            let who = if msg.sender.as_deref() == Some("me") {
                "Epstein".red().bold().to_string()
            } else {
                msg.conversation_name.cyan().to_string()
            };
            let stars = msg.star_count.unwrap_or(0);
            println!(
                "  {} {} ★{} [{}]",
                who,
                msg.time.as_deref().unwrap_or("").dimmed(),
                stars,
                msg.conversation_slug.dimmed()
            );
            let text = msg.text.as_deref().unwrap_or("[no content]");
            for line in textwrap::fill(text, 72).lines() {
                println!("    {}", line);
            }
            println!();
        }
    } else {
        match slug {
            Some(s) => {
                let messages = client.get_messages(s).await?;
                println!(
                    "Conversation with {} ({} messages)\n",
                    s.cyan(),
                    messages.len()
                );
                for msg in &messages {
                    let text = msg.text.as_deref().unwrap_or("[no content]");
                    let time = msg.time.as_deref().unwrap_or("");
                    let is_epstein = msg.sender.as_deref() == Some("me");

                    if is_epstein {
                        println!("  {} {}", "Epstein".red().bold(), time.dimmed());
                    } else {
                        println!("  {} {}", s.cyan(), time.dimmed());
                    }

                    let wrapped = textwrap::fill(text, 72);
                    for line in wrapped.lines() {
                        if is_epstein {
                            println!("    {}", line.green());
                        } else {
                            println!("    {}", line);
                        }
                    }
                    println!();
                }
            }
            None => {
                let convos = client.get_conversations().await?;
                println!("{}\n", "iMessage Conversations".bold());
                for c in &convos {
                    let count = c.message_count.unwrap_or(0);
                    let last = c.last_message.as_deref().unwrap_or("");
                    let time = c.time.as_deref().unwrap_or("");
                    let preview: String = last.chars().take(60).collect();

                    println!("  {} {} ({} msgs)", c.name.cyan(), time.dimmed(), count);
                    if !preview.is_empty() {
                        println!("  {}", preview.dimmed());
                    }
                    println!("  slug: {}", c.slug.dimmed());
                    println!();
                }
            }
        }
    }
    Ok(())
}

async fn cmd_topics(client: &api::Client) -> Result<(), String> {
    let taxonomy = client.get_topics().await?;
    println!("{}", "Topic Categories".bold());
    if let Some(total) = taxonomy.total_threads {
        println!("  {} classified threads\n", total);
    }
    for category in &taxonomy.categories {
        let count = category
            .thread_count
            .map(|c| format!(" ({c})"))
            .unwrap_or_default();
        println!("{}{}", category.name.bold(), count.dimmed());
        println!("  {}", category.id.cyan());
        if let Some(desc) = &category.description
            && !desc.is_empty()
        {
            let short: String = desc.chars().take(140).collect();
            println!("  {}", short.dimmed());
        }
        for sub in &category.children {
            let sub_count = sub
                .thread_count
                .map(|c| format!(" ({c})"))
                .unwrap_or_default();
            println!("    {} {} {}", sub.id.cyan(), sub.name, sub_count.dimmed());
        }
        println!();
    }
    Ok(())
}

async fn cmd_topic(client: &api::Client, id: &str, page: u32, limit: usize) -> Result<(), String> {
    let result = client.get_topic_threads(id, page).await?;
    if result.threads.is_empty() {
        println!("No threads found for topic \"{}\" on page {}", id, page);
        return Ok(());
    }
    println!(
        "Topic {} — page {} ({} threads):\n",
        id.cyan(),
        page,
        result.threads.len()
    );
    for thread in result.threads.iter().take(limit) {
        let date: String = thread
            .date
            .as_deref()
            .unwrap_or("")
            .chars()
            .take(10)
            .collect();
        let count = thread.message_count.unwrap_or(1);
        let sender = thread.sender.as_deref().unwrap_or("Unknown");
        let subject = thread.subject.as_deref().unwrap_or("(no subject)");
        println!(
            "  {} {} {}",
            date.dimmed(),
            sender.cyan(),
            format!("({count})").dimmed()
        );
        println!("  {}", subject.bold());
        if let Some(preview) = &thread.preview {
            let clean: String = preview
                .chars()
                .take(140)
                .collect::<String>()
                .replace('\n', " ");
            println!("  {}", clean.dimmed());
        }
        let volume = thread
            .email_drop_id
            .as_deref()
            .map(|v| format!("  [{v}]"))
            .unwrap_or_default();
        println!("  {}{}", thread.doc_id.dimmed(), volume.dimmed());
        println!();
    }
    if result.threads.len() > limit {
        println!(
            "  ... and {} more on this page",
            result.threads.len() - limit
        );
    }
    if result.has_more {
        println!("  More results available: --page {}", page + 1);
    }
    if !result.co_occurrence.is_empty() {
        let related: Vec<String> = result
            .co_occurrence
            .iter()
            .take(6)
            .map(|c| format!("{} ({})", c.topic_id, c.co_count))
            .collect();
        println!("  Related topics: {}", related.join(", "));
    }
    Ok(())
}

async fn cmd_attachments(client: &api::Client, doc_id: &str) -> Result<(), String> {
    let response = client.get_thread(doc_id).await?;
    let mut found = 0usize;
    for msg in &response.thread.messages {
        if msg.attachments.unwrap_or(0) == 0 {
            continue;
        }
        let attachments = client.get_attachments(&msg.id).await?;
        if attachments.is_empty() {
            continue;
        }
        if found == 0 {
            println!("Attachments in thread {}:\n", doc_id.cyan());
        }
        found += attachments.len();
        let sender = msg.sender_name.as_deref().unwrap_or("Unknown");
        let date = msg.formatted_date.as_deref().unwrap_or("");
        println!(
            "  {} — {} {} ({})",
            msg.id.dimmed(),
            sender.cyan(),
            date.dimmed(),
            attachments.len()
        );
        for att in &attachments {
            let size = att
                .size
                .map(|s| {
                    if s >= 1_000_000 {
                        format!("{:.1}MB", s as f64 / 1_000_000.0)
                    } else if s >= 1_000 {
                        format!("{:.0}KB", s as f64 / 1_000.0)
                    } else {
                        format!("{s}B")
                    }
                })
                .unwrap_or_default();
            let kind = att.content_type.as_deref().unwrap_or("unknown");
            println!(
                "    {}  {}  {}  {}",
                att.id.cyan(),
                att.filename.bold(),
                kind.dimmed(),
                size.dimmed()
            );
            if let Some(sender) = &att.sender_name
                && !sender.is_empty()
            {
                println!("      from: {}", sender.dimmed());
            }
            println!(
                "      download: jmail attachment {} -o {}",
                att.id, att.filename
            );
        }
        println!();
    }
    if found == 0 {
        println!("No attachments found in thread {}", doc_id);
    }
    Ok(())
}

async fn cmd_attachment(
    client: &api::Client,
    id: &str,
    output: Option<&str>,
) -> Result<(), String> {
    println!("Downloading attachment {} ...", id.cyan());
    let (bytes, filename) = client.download_attachment(id).await?;
    let out_path = output
        .map(str::to_string)
        .or(filename)
        .unwrap_or_else(|| id.to_string());
    std::fs::write(&out_path, &bytes).map_err(|e| format!("writing {}: {e}", out_path))?;
    println!("Saved to {} ({} bytes)", out_path.bold(), bytes.len());
    Ok(())
}

fn print_flight(f: &api::Flight) {
    let dep_code = f.departure.airport_code.as_deref().unwrap_or("???");
    let arr_code = f.arrival.airport_code.as_deref().unwrap_or("???");
    let dep_city = f.departure.city.as_deref().unwrap_or("");
    let arr_city = f.arrival.city.as_deref().unwrap_or("");
    let date = f.departure.date.as_deref().unwrap_or("");
    let aircraft = f.aircraft.registration.as_deref().unwrap_or("Unknown");
    let duration = f
        .duration_minutes
        .map(|m| format!("{}h{}m", m / 60, m % 60))
        .unwrap_or_default();

    let notable_marker = if f.notable == Some(true) {
        " ★".yellow().to_string()
    } else {
        String::new()
    };

    println!(
        "  {} → {} {} {}{}",
        dep_code.cyan().bold(),
        arr_code.cyan().bold(),
        date.dimmed(),
        duration.dimmed(),
        notable_marker
    );
    if !dep_city.is_empty() || !arr_city.is_empty() {
        println!("  {} → {}", dep_city, arr_city);
    }
    println!("  Aircraft: {}", aircraft.dimmed());

    if !f.passengers.is_empty() {
        let names: Vec<&str> = f.passengers.iter().map(|p| p.name.as_str()).collect();
        println!("  Passengers: {}", names.join(", ").yellow());
    }
    if !f.crew.is_empty() {
        let names: Vec<String> = f
            .crew
            .iter()
            .map(|p| {
                if let Some(role) = &p.role {
                    format!("{} ({})", p.name, role)
                } else {
                    p.name.clone()
                }
            })
            .collect();
        println!("  Crew: {}", names.join(", ").dimmed());
    }
    println!("  {}", f.id.dimmed());
    println!();
}

fn print_order(order: &api::AmazonOrder) {
    let name = order
        .product_title
        .as_deref()
        .or(order.product_name.as_deref())
        .unwrap_or("Unknown product");
    let truncated: String = name.chars().take(80).collect();

    let price_str = order
        .price
        .or(order.product_price)
        .map(|p| format!("${:.2}", p))
        .unwrap_or_default();

    let date = order
        .delivery_date
        .as_deref()
        .or(order.order_date.as_deref())
        .unwrap_or("");
    let date_short: String = date.chars().take(10).collect();

    let status = order.status.as_deref().unwrap_or("");
    let status_display = match status {
        "verified_match" => "✓".green().to_string(),
        "no_url" => "?".yellow().to_string(),
        _ => status.dimmed().to_string(),
    };

    println!(
        "  {} {} {}",
        truncated.cyan(),
        price_str.bold(),
        status_display
    );
    if !date_short.is_empty() {
        println!("  {}", date_short.dimmed());
    }
    if let Some(asin) = &order.product_asin {
        println!("  ASIN: {}", asin.dimmed());
    }
    println!("  {}", order.id.dimmed());
    println!();
}

fn print_thread_summary(thread: &api::ThreadSummary, matched: Option<&api::MatchedEmail>) {
    let subject = thread.subject.as_deref().unwrap_or("(no subject)");
    let sender = thread.latest_sender_name.as_deref().unwrap_or("Unknown");
    let date = thread.formatted_date.as_deref().unwrap_or("");
    let doc_id = thread.doc_id.as_deref().unwrap_or("");
    let stars = thread.star_count.unwrap_or(0);

    let star_str = if stars > 0 {
        format!(" ★{stars}")
    } else {
        String::new()
    };

    let count_str = if thread.count.unwrap_or(1) > 1 {
        format!(" ({})", thread.count.unwrap())
    } else {
        String::new()
    };

    let redact_marker = if thread.is_redacted == Some(true) {
        " [R]".red().to_string()
    } else {
        String::new()
    };

    let attach_count = thread.attachments.unwrap_or(0);
    let attach_marker = if attach_count > 0 {
        format!(" [{attach_count} att]").dimmed().to_string()
    } else {
        String::new()
    };

    println!(
        "  {} {} {}{}{}{}",
        sender.cyan(),
        date.dimmed(),
        count_str.dimmed(),
        star_str.yellow(),
        redact_marker,
        attach_marker
    );
    println!("  {}", subject.bold());

    if let Some(m) = matched {
        if let Some(content) = &m.content_markdown {
            let preview: String = content.chars().take(120).collect();
            let clean = preview.replace('\n', " ");
            println!("  {}", clean.dimmed());
        }
    } else if let Some(preview) = &thread.preview {
        let rendered = html2text::from_read(preview.as_bytes(), 120).unwrap_or_default();
        let clean = rendered.lines().next().unwrap_or("").to_string();
        let trimmed: String = clean.chars().take(120).collect();
        println!("  {}", trimmed.dimmed());
    }

    println!("  {}", doc_id.dimmed());
    println!();
}

fn print_document(doc: &api::Document) {
    let name = doc.original_filename.as_deref().unwrap_or(&doc.id);
    let folder = doc.ui_document_folder_path.as_deref().unwrap_or("");
    let pages = doc.page_count.map(|p| format!("{p}p")).unwrap_or_default();
    let size_str = doc
        .size
        .map(|s| {
            if s > 1_000_000 {
                format!("{:.1}MB", s as f64 / 1_000_000.0)
            } else if s > 1_000 {
                format!("{:.0}KB", s as f64 / 1_000.0)
            } else {
                format!("{s}B")
            }
        })
        .unwrap_or_default();
    let redacted = if doc.redacted == Some(true) {
        " [REDACTED]".red().to_string()
    } else {
        String::new()
    };

    println!(
        "  {} {} {}{}",
        name.cyan(),
        pages.dimmed(),
        size_str.dimmed(),
        redacted
    );
    if !folder.is_empty() {
        println!("  {}", folder.dimmed());
    }
    println!("  {}", doc.id.dimmed());

    if let Some(tags) = &doc.tags
        && let Some(people) = tags.get("people")
        && let Some(arr) = people.as_array()
    {
        let names: Vec<&str> = arr.iter().filter_map(|v| v.as_str()).take(5).collect();
        if !names.is_empty() {
            println!("  People: {}", names.join(", ").yellow());
        }
    }
    println!();
}
