use teloxide::prelude::*;
use teloxide::types::{InlineQueryResultArticle, InputMessageContent, InputMessageContentText, InlineKeyboardMarkup, InlineKeyboardButton};
use rand::rngs::StdRng;
use rand::SeedableRng;
use rand::Rng;
use std::env;
use dotenv::dotenv;
use std::sync::Mutex;

#[tokio::main]
async fn main() {
    dotenv().ok();
    
    let bot_token = env::var("TELOXIDE_TOKEN").expect("Нет токена");
    let bot = Bot::new(bot_token);
    
    println!("Бот работает");
    
    teloxide::repl(bot, |bot: Bot, query: InlineQuery| async move {
        let mut rng = StdRng::from_entropy();
        let num: u8 = rng.gen_range(50..=100);
        
        let text = format!("📊 Анализ завершен...\n🔞 Ваш уровень deziggnn составляет: {}%\n┗(°.°)┛", num);
        
        let content = InputMessageContent::Text(InputMessageContentText::new(text));
        
        let result = InlineQueryResultArticle::new(
            format!("id_{}_{}", num, rand::random::<u32>()),
            format!("Показать результат: {}%", num),
            content,
        )
        .reply_markup(InlineKeyboardMarkup::new(vec![vec![
            InlineKeyboardButton::switch_inline_query_current_chat(
                "🔄 Перепроверить".to_string(),
                "🧐".to_string()
            )
        ]]));
        
        bot.answer_inline_query(query.id, vec![result.into()]).await?;
        Ok(())
    }).await;
}
