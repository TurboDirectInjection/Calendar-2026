// Wait for LPTIM update interval (1 s if clock enabled)
// 

// includes function that maps time/date from RTC to lit LEDs, 
// second function that maps lit LED to pin +/- activation,
// third that bilds time-division multiplexing table 
//  (sequence of pins to activate/deactivate, for DMA to cycle through)

#![no_std]

use embassy_stm32::rtc;
// use jiff::Unit::{Year, Week, Day, Hour, Minute, Second};
use chrono::{Datelike, Timelike};
use jiff::civil::date;

/// Map Chrono day of the week enum to Embassy
fn weekday_chrono_to_rtc(week_from: chrono::Weekday) -> rtc::DayOfWeek {
    match week_from {
        chrono::Weekday::Mon => rtc::DayOfWeek::Monday,
        chrono::Weekday::Tue => rtc::DayOfWeek::Tuesday,
        chrono::Weekday::Wed => rtc::DayOfWeek::Wednesday,
        chrono::Weekday::Thu => rtc::DayOfWeek::Thursday,
        chrono::Weekday::Fri => rtc::DayOfWeek::Friday,
        chrono::Weekday::Sat => rtc::DayOfWeek::Saturday,
        chrono::Weekday::Sun => rtc::DayOfWeek::Sunday,
    }
}

/// Map Embassy day of the week enum to Chrono
fn weekday_rtc_to_chrono(week_from: rtc::DayOfWeek) -> chrono::Weekday {
    match week_from {
        rtc::DayOfWeek::Monday      => chrono::Weekday::Mon,
        rtc::DayOfWeek::Tuesday     => chrono::Weekday::Tue,
        rtc::DayOfWeek::Wednesday   => chrono::Weekday::Wed,
        rtc::DayOfWeek::Thursday    => chrono::Weekday::Thu,
        rtc::DayOfWeek::Friday      => chrono::Weekday::Fri,
        rtc::DayOfWeek::Saturday    => chrono::Weekday::Sat,
        rtc::DayOfWeek::Sunday      => chrono::Weekday::Sun,
    }
}

/// Maps chrono NaiveDateTime struct to Embassy format for use in the RTC
fn datetime_chrono_to_rtc(date_from: &chrono::NaiveDateTime) -> rtc::DateTime {
    // Grab time & date directly
    let year    = date_from.year() as u16;
    let month    = date_from.month() as u8;
    let day     = date_from.day() as u8;
    let hour    = date_from.hour() as u8;
    let minute      = date_from.minute() as u8;
    let second      = date_from.second() as u8;

    let usecond: u32 = 0; // We don't need that precision here

    let day_of_week = weekday_chrono_to_rtc(date_from.weekday());
    // This technically works but I'm trying to be more rustic here
    // let day_of_week = (date_from.weekday().num_days_from_monday() + 1) as u8;

    let date_to = rtc::DateTime::from(
        year, month, day, day_of_week, hour, minute, second, usecond
    );

    match date_to {
        Ok(date_to) => date_to,
        Err(e) => panic!("Invalid datetime: {e:?}")
    }
}

fn datetime_rtc_to_chrono(date_from: rtc::DateTime) -> chrono::NaiveDateTime {
    let year = date_from.year() as i32;
    let month = date_from.month() as u32;
    let day = date_from.day() as u32;

    let date = match chrono::NaiveDate::from_ymd_opt(year, month, day) {
        Some(date) => date,
        None => panic!("Invalid date: {year:?}, {month:?}, {day:?}")
    };

    let hour = date_from.hour() as u32;
    let min = date_from.minute() as u32;
    let sec = date_from.second() as u32;

    let time = match chrono::NaiveTime::from_hms_opt(hour, min, sec) {
        Some(time) => time,
        None => panic!("Invalid time: {hour:?} : {min:?} : {sec:?}")
    };

    chrono::NaiveDateTime::new(date, time)
}

fn year_to_led (year: u8) -> u32 {
    return 0;
}

fn rtc_to_leds() {
    
}