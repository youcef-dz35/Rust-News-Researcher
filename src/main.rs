use axum::http::StatusCode;
use axum::{extract::Query, response::Html, routing::get, Router};
use dotenvy::dotenv;
use reqwest::Client;
use serde::Deserialize;
use std::{env, net::SocketAddr};

#[derive(Deserialize)]
struct SearchQuery {
    topic: String,
}

#[derive(Debug, Deserialize)]
struct NewsApiResponse {
    status: String,
    totalResults: Option<u32>,
    articles: Vec<Article>,
}

#[derive(Debug, Deserialize)]
struct Article {
    source: Option<Source>,
    author: Option<String>,
    title: Option<String>,
    description: Option<String>,
    url: Option<String>,
    urlToImage: Option<String>,
    publishedAt: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Source {
    id: Option<String>,
    name: Option<String>,
}

#[tokio::main]
async fn main() {
    // loads .env in project root if present
    dotenv().ok();

    let app = Router::new()
        .route("/", get(show_form))
        .route("/search", get(search_news));

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on http://{}", addr);
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .expect("server error");
}

async fn show_form() -> Html<&'static str> {
    Html(
        r#"
    <!doctype html>
    <html lang="en">
      <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <title>Rust News Researcher</title>
        <style>
          * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
          }

          body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
            color: #333;
          }

          .container {
            background: white;
            padding: 3rem 2rem;
            border-radius: 20px;
            box-shadow: 0 20px 40px rgba(0,0,0,0.1);
            text-align: center;
            max-width: 500px;
            width: 90%;
          }

          h1 {
            color: #333;
            margin-bottom: 2rem;
            font-size: 2.5rem;
            font-weight: 700;
            background: linear-gradient(135deg, #667eea, #764ba2);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
          }

          form {
            display: flex;
            flex-direction: column;
            gap: 1.5rem;
          }

          input[type="text"] {
            padding: 1rem 1.5rem;
            border: 2px solid #e1e5e9;
            border-radius: 50px;
            font-size: 1rem;
            transition: all 0.3s ease;
            outline: none;
          }

          input[type="text"]:focus {
            border-color: #667eea;
            box-shadow: 0 0 0 3px rgba(102, 126, 234, 0.1);
          }

          button {
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            border: none;
            padding: 1rem 2rem;
            border-radius: 50px;
            font-size: 1.1rem;
            font-weight: 600;
            cursor: pointer;
            transition: all 0.3s ease;
            text-transform: uppercase;
            letter-spacing: 1px;
          }

          button:hover {
            transform: translateY(-2px);
            box-shadow: 0 10px 25px rgba(102, 126, 234, 0.3);
          }

          button:active {
            transform: translateY(0);
          }

          .subtitle {
            color: #666;
            margin-bottom: 2rem;
            font-size: 1.1rem;
          }

          .trending-topics {
            margin-top: 2rem;
          }

          .trending-title {
            color: #666;
            font-size: 0.9rem;
            margin-bottom: 1rem;
            text-transform: uppercase;
            letter-spacing: 1px;
            font-weight: 600;
          }

          .topic-chips {
            display: flex;
            flex-wrap: wrap;
            gap: 0.75rem;
            justify-content: center;
          }

          .topic-chip {
            background: rgba(102, 126, 234, 0.1);
            color: #667eea;
            padding: 0.5rem 1rem;
            border-radius: 25px;
            text-decoration: none;
            font-size: 0.9rem;
            font-weight: 500;
            transition: all 0.3s ease;
            border: 2px solid transparent;
          }

          .topic-chip:hover {
            background: #667eea;
            color: white;
            transform: translateY(-2px);
            box-shadow: 0 5px 15px rgba(102, 126, 234, 0.3);
          }

          @media (max-width: 768px) {
            .container {
              margin: 1rem;
              padding: 2rem 1.5rem;
            }

            h1 {
              font-size: 2rem;
            }
          }
        </style>
      </head>
      <body>
        <div class="container">
          <h1>🦀 Rust News Researcher</h1>
          <p class="subtitle">Discover the latest news on any topic</p>
          <form action="/search" method="get">
            <input type="text" name="topic" placeholder="Enter topic (e.g. ai, rust, climate)" required>
            <button type="submit">🔍 Search News</button>
          </form>
          <div class="trending-topics">
            <p class="trending-title">🔥 Trending Topics</p>
            <div class="topic-chips">
              <a href="/search?topic=artificial+intelligence" class="topic-chip">🤖 AI</a>
              <a href="/search?topic=cryptocurrency" class="topic-chip">₿ Crypto</a>
              <a href="/search?topic=climate+change" class="topic-chip">🌍 Climate</a>
              <a href="/search?topic=space+exploration" class="topic-chip">🚀 Space</a>
              <a href="/search?topic=technology" class="topic-chip">💻 Tech</a>
              <a href="/search?topic=electric+vehicles" class="topic-chip">⚡ EVs</a>
              <a href="/search?topic=cybersecurity" class="topic-chip">🔒 Security</a>
              <a href="/search?topic=renewable+energy" class="topic-chip">☀️ Energy</a>
            </div>
          </div>
        </div>
      </body>
    </html>
    "#,
    )
}

async fn search_news(
    Query(params): Query<SearchQuery>,
) -> Result<Html<String>, (StatusCode, String)> {
    // read API key from env
    let api_key = env::var("NEWS_API_KEY").map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "NEWS_API_KEY env var not set. Create a .env file with NEWS_API_KEY=your_key"
                .to_string(),
        )
    })?;

    // build request URL safely
    let mut url = reqwest::Url::parse("https://newsapi.org/v2/everything").map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("invalid base url: {}", e),
        )
    })?;
    url.query_pairs_mut()
        .append_pair("q", &params.topic)
        .append_pair("pageSize", "10")
        .append_pair("sortBy", "publishedAt")
        .append_pair("language", "en")
        .append_pair("apiKey", &api_key);

    let client = Client::new();
    let resp = client
        .get(url)
        .header("User-Agent", "Rust News Researcher/1.0")
        .send()
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_GATEWAY,
                format!("Failed to contact news provider: {}", e),
            )
        })?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err((
            StatusCode::BAD_GATEWAY,
            format!("News provider error {}: {}", status, text),
        ));
    }

    let news: NewsApiResponse = resp.json().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to parse JSON: {}", e),
        )
    })?;

    // render a modern HTML page with enhanced styling
    let mut html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>News Results - Rust News Researcher</title>
    <style>
        * {{
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }}

        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
            background: linear-gradient(135deg, #f5f7fa 0%, #c3cfe2 100%);
            min-height: 100vh;
            color: #333;
            line-height: 1.6;
        }}

        .header {{
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 2rem 0;
            text-align: center;
            margin-bottom: 2rem;
            box-shadow: 0 4px 12px rgba(0,0,0,0.1);
        }}

        .header h1 {{
            font-size: 2.5rem;
            margin-bottom: 0.5rem;
        }}

        .search-again {{
            display: inline-block;
            background: rgba(255,255,255,0.2);
            color: white;
            padding: 0.5rem 1rem;
            border-radius: 25px;
            text-decoration: none;
            margin-top: 1rem;
            transition: background 0.3s ease;
        }}

        .search-again:hover {{
            background: rgba(255,255,255,0.3);
        }}

        .container {{
            max-width: 1200px;
            margin: 0 auto;
            padding: 0 1rem;
        }}

        .results-grid {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(350px, 1fr));
            gap: 2rem;
            margin-bottom: 3rem;
        }}

        .article-card {{
            background: white;
            border-radius: 15px;
            overflow: hidden;
            box-shadow: 0 8px 25px rgba(0,0,0,0.1);
            transition: transform 0.3s ease, box-shadow 0.3s ease;
        }}

        .article-card:hover {{
            transform: translateY(-5px);
            box-shadow: 0 15px 35px rgba(0,0,0,0.15);
        }}

        .article-image {{
            width: 100%;
            height: 200px;
            object-fit: cover;
            background: linear-gradient(45deg, #f0f2f5, #e1e5e9);
        }}

        .no-image {{
            height: 200px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
            font-size: 3rem;
        }}

        .article-content {{
            padding: 1.5rem;
        }}

        .article-title {{
            font-size: 1.3rem;
            font-weight: 700;
            color: #333;
            margin-bottom: 0.5rem;
            text-decoration: none;
            display: block;
            transition: color 0.3s ease;
        }}

        .article-title:hover {{
            color: #667eea;
        }}

        .article-meta {{
            display: flex;
            justify-content: space-between;
            align-items: center;
            margin-bottom: 1rem;
            font-size: 0.9rem;
            color: #666;
        }}

        .article-source {{
            background: #667eea;
            color: white;
            padding: 0.25rem 0.75rem;
            border-radius: 15px;
            font-weight: 600;
            font-size: 0.8rem;
        }}

        .article-date {{
            color: #888;
        }}

        .article-description {{
            color: #555;
            line-height: 1.6;
            margin-bottom: 1rem;
        }}

        .read-more {{
            display: inline-block;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 0.5rem 1rem;
            border-radius: 25px;
            text-decoration: none;
            font-weight: 600;
            font-size: 0.9rem;
            transition: all 0.3s ease;
        }}

        .read-more:hover {{
            transform: translateY(-2px);
            box-shadow: 0 5px 15px rgba(102, 126, 234, 0.3);
        }}

        .no-results {{
            text-align: center;
            padding: 3rem;
            color: #666;
            font-size: 1.2rem;
        }}

        @media (max-width: 768px) {{
            .results-grid {{
                grid-template-columns: 1fr;
                gap: 1.5rem;
            }}

            .header h1 {{
                font-size: 2rem;
            }}

            .article-card {{
                margin: 0 0.5rem;
            }}
        }}
    </style>
</head>
<body>
    <div class="header">
        <h1>📰 News Results</h1>
        <p>Search results for "<strong>{}</strong>"</p>
        <a href="/" class="search-again">🔍 Search Again</a>
    </div>
    <div class="container">
        <div class="results-grid">
"#,
        html_escape::encode_text(&params.topic)
    );

    if news.articles.is_empty() {
        html.push_str(r#"<div class="no-results">No articles found for this topic. Try a different search term!</div>"#);
    } else {
        for article in news.articles.iter() {
            let title = article.title.as_deref().unwrap_or("No title");
            let url = article.url.as_deref().unwrap_or("#");
            let desc = article
                .description
                .as_deref()
                .unwrap_or("No description available");
            let image_url = article.urlToImage.as_deref();
            let src = article
                .source
                .as_ref()
                .and_then(|s| s.name.as_deref())
                .unwrap_or("Unknown Source");
            let published = article.publishedAt.as_deref().unwrap_or("");

            // Format the date nicely
            let formatted_date = if !published.is_empty() {
                published.split('T').next().unwrap_or(published)
            } else {
                "Unknown date"
            };

            html.push_str(&format!(
                r#"<article class="article-card">
                    {}
                    <div class="article-content">
                        <a href="{}" target="_blank" class="article-title">{}</a>
                        <div class="article-meta">
                            <span class="article-source">{}</span>
                            <span class="article-date">{}</span>
                        </div>
                        <p class="article-description">{}</p>
                        <a href="{}" target="_blank" class="read-more">Read Full Article →</a>
                    </div>
                </article>"#,
                if let Some(img_url) = image_url {
                    format!(r#"<img src="{}" alt="{}" class="article-image" onerror="this.style.display='none'; this.nextElementSibling.style.display='flex';">
                            <div class="no-image" style="display:none;">📰</div>"#,
                            html_escape::encode_text(img_url),
                            html_escape::encode_text(title))
                } else {
                    r#"<div class="no-image">📰</div>"#.to_string()
                },
                html_escape::encode_text(url),
                html_escape::encode_text(title),
                html_escape::encode_text(src),
                html_escape::encode_text(formatted_date),
                html_escape::encode_text(desc),
                html_escape::encode_text(url)
            ));
        }
    }

    html.push_str(
        r#"        </div>
    </div>
</body>
</html>"#,
    );
    Ok(Html(html))
}
