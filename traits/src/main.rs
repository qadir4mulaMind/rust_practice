trait Summery {
    fn summarize(&self) -> String{
        format!("Read mode...")
    }
}

impl Summery for Tweet {
    fn summarize(&self) -> String {
        format!("Tweet by {}: {}", self.username, self.content)
    }
}

impl Summery for NewsArticle {
    fn summarize(&self) -> String {
        format!("Tweet by {}: {}", self.author, self.content)
    }
}

struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

fn news_aggregator(source: impl Summery) {
    println!("There is a news in the market.");
    println!("{}", source.summarize());
}

fn main() {
    let tweet = Tweet {
        username: String::from("gyneshkumar"),
        content: String::from("Vijay Maliya pese lekar bhag gya hai india se."),
        reply: false,
        retweet: false,
    };

    news_aggregator(tweet);
    println!();

    let article = NewsArticle {
        headline: String::from("Neerav modi ne bheja india mein khoob sara pesa"),
        location: String::from("New Delhi"),
        author: String::from("amitshah"),
        content: String::from("Neerav modi ne trump ko thappad mara."),
    };

    news_aggregator(article);
}
