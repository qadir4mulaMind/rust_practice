struct NewsArticle{
    headline: String, 
    location: String, 
    author: String, 
    content: String
}

struct Tweet{
    username: String,
    content: String,
    reply: bool, 
    retweet: bool
}

fn news_aggregator_tweet(tweet: Tweet){
    println!("There is a news in the market.");
    println!("The news is {} and it is published by {}.", tweet.content, tweet.username);
}

fn news_article(article: NewsArticle){
    println!("There is a news in the market.");
    println!("The news is {} and it is published by {}.", article.content, article.author);
}

fn main() {
    println!("Hello, world!");
}
