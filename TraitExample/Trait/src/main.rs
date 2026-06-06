pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct Artical {
    title: String,
    author: String,
    content: String,
}

impl Summary for Artical {
    fn summarize(&self) -> String {
        format!("{}. {}", self.title, self.author)
    }
}

pub struct Tweet {
    pub user_name: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl<T> Summary for Vec<T> {
    fn summarize(&self) -> String {
        format!("Có {} phần tử trong Vector nè", self.len())
    }
}

fn notify<T>(data: &T) 
    where T: Summary
{
    println!("Tóm tắt nội dung của data có type bất kỳ mang hành vi Summary");
    println!("Data: {}", data.summarize());
}

fn main() {
    let article = Artical {
        title: String::from("Tin nóng hổi vừa thổi vừa nghe"),
        author: String::from("Kha hài hước"),
        content: String::from("Kha đang học Rust")
    };

    let vec = vec![1, 2, 3];
    
    notify(&article);
    notify(&vec);
}
