// модули
use teloxide::prelude::*;
use teloxide::types::{InlineQueryResultArticle, InputMessageContent, InlineKeyboardMarkup};
use rand::Rng;
use std::env;
use dotenv::dotenv;

#[tokio::main]
async fn main() {
    dotenv().ok();
    let bot_token = env::var("TELOXIDE_TOKEN").expect("Не найден TELOXIDE_TOKEN в .env");
    let bot = Bot::new(bot_token); 
    log::info!("Бот @deziggnn запущен и ждет inline запросов...");
        teloxide::repl(bot, handle_inline_query).await;
}

// Основной обработчик. Сюда прилетает всё, что вводят после "@deziggnn "
// query: Это текст, который ввел пользователь (нам он не важен для рандома, но логика требует его)
async fn handle_inline_query(bot: Bot, q: InlineQuery) -> ResponseResult<()> {
    // Генерируем случайное целое число от 50 до 100 включительно
    let mut rng = rand::thread_rng();
    let gay_percentage: u8 = rng.gen_range(50..=101); // Верхняя граница не включена, поэтому 101, чтобы поймать 100
    
    // Формируем текст, который вылетит в чат
    let result_text = format!(
        "📊 Анализ завершен...\n🔞 Ваш уровень deziggnn составляет: {}%\n┗(°.°)┛",
        gay_percentage
    );
    
    // Создаем *один* результат (статью), который появится в всплывающем окне выбора
    let article = InlineQueryResultArticle::new(
        // Уникальный ID для этого результата (Telegram запрещает дубли, делаем через время + рандом)
        format!("result_{}_{}", gay_percentage, rng.gen::<u32>()), 
        // Текст, который видит пользователь в КНОПКЕ всплывающего окна до отправки
        format!("Показать результат: {}%", gay_percentage),
        // Что реально уйдет в чат после клика
        InputMessageContent::Text(result_text),
    )
    // Небольшой финальный штрих: по желанию добавляем кнопку под сообщением (перезапустить)
    .reply_markup(InlineKeyboardMarkup::default()
        .append_row(vec![
            // Кнопка, которая снова вызовет inline режим для быстрой проверки
            InlineKeyboardButton::switch_inline_query_current_chat("🔄 Перепроверить", "🧐")
        ])
    );

    // Отправляем ответ Telegram. Параметр `cache_time` 0 — чтобы каждый раз результат обновлялся,
    // а не держался из кеша.
    bot.answer_inline_query(&q.id, vec![article])
        .cache_time(0)
        .is_personal(true) // Делаем результаты персональными для каждого юзера
        .await?;

    Ok(())
}