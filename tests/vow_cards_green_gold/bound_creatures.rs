use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn night(g: &mut Game) {
    g.become_day_night(DayNight::Night);
    g.prepare_triggers();
    settle(g);
}
fn cast_named(g: &mut Game, name: &str) -> CardId {
    let player = g.state.active;
    let id = put(g, player, name, Zone::Hand);
    cast(g, id, None);
    settle(g);
    id
}
fn controlled_tokens(g: &Game, p: Player, subtype: &str) -> Vec<CardId> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|o| {
            o.is_token()
                && o.zone == Zone::Battlefield
                && o.controller == p
                && o.has_subtype(subtype)
        })
        .map(|o| o.id)
        .collect()
}
#[test]
fn prisoner_changes_from_defender_to_compulsory_attacker_and_raider_restricts_blockers() {
    let p = Player::P0;
    let mut g = scenario(p);
    let prisoner = cast_named(&mut g, "Weary Prisoner");
    let mariner = cast_named(&mut g, "Hookhand Mariner");
    for id in [prisoner, mariner] {
        g.state.objects[id as usize].summoning_sick = false;
    }
    let weak = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let strong = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let mut day = g.clone();
    day.state.step = Step::Attackers;
    day.state.pending = Pending::Attackers;
    reject(&mut day, Action::Attack { card: prisoner });
    night(&mut g);
    assert_eq!(
        g.object_view(prisoner).card,
        Card::from_name("Wrathful Jailbreaker").unwrap()
    );
    assert_eq!(
        g.object_view(mariner).card,
        Card::from_name("Riphook Raider").unwrap()
    );
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: mariner });
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: prisoner });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(
        &mut g,
        Action::Block {
            blocker: weak,
            attacker: mariner,
        },
    );
    act(
        &mut g,
        Action::Block {
            blocker: strong,
            attacker: mariner,
        },
    );
}
#[test]
fn infestation_and_weaver_use_the_face_current_for_each_event() {
    let p = Player::P1;
    let mut g = scenario(p);
    let caster = cast_named(&mut g, "Weaver of Blossoms");
    let expert = cast_named(&mut g, "Infestation Expert");
    assert_eq!(controlled_tokens(&g, p, "Insect").len(), 1);
    g.state.objects[caster as usize].summoning_sick = false;
    let has_red = |g: &Game, n| {
        g.legal_actions().iter().any(|a| matches!(a,Action::ActivateMana{card,production,..} if *card==caster && *production==[0,0,0,n,0,0]))
    };
    assert!(has_red(&g, 1));
    assert!(!has_red(&g, 2));
    night(&mut g);
    assert_eq!(
        g.object_view(caster).card,
        Card::from_name("Blossom-Clad Werewolf").unwrap()
    );
    assert_eq!(
        g.object_view(expert).card,
        Card::from_name("Infested Werewolf").unwrap()
    );
    assert!(has_red(&g, 2));
    assert!(!has_red(&g, 1));
    g.state.objects[expert as usize].summoning_sick = false;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: expert });
    act(&mut g, Action::FinishAttackers);
    settle(&mut g);
    assert_eq!(controlled_tokens(&g, p, "Insect").len(), 3);
}
#[test]
fn stalker_can_cast_off_turn_for_two_extra_mana_and_enters_as_the_ambusher_at_night() {
    let p = Player::P0;
    let mut g = scenario(p.other());
    night(&mut g);
    let stalker = put(&mut g, p, "Oakshade Stalker", Zone::Hand);
    act(&mut g, Action::Pass);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 2];
    assert!(
        !g.legal_actions()
            .contains(&Action::AnnounceFlashSurcharge { card: stalker })
    );
    g.state.players[p.index()].mana[5] = 4;
    act(&mut g, Action::AnnounceFlashSurcharge { card: stalker });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(
        g.object_view(stalker).card,
        Card::from_name("Moonlit Ambusher").unwrap()
    );
    assert_eq!(stats(&g, stalker), (6, 3));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}
#[test]
fn rural_recruit_trains_with_its_boar_and_sharpshooter_trains_in_the_same_attack() {
    let p = Player::P0;
    let mut g = scenario(p);
    let rural = cast_named(&mut g, "Rural Recruit");
    let shot = cast_named(&mut g, "Apprentice Sharpshooter");
    let boar = controlled_tokens(&g, p, "Boar")[0];
    assert_eq!(stats(&g, boar), (3, 1));
    assert!(g.keywords(shot).contains(Keywords::REACH));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [rural, shot, boar] {
        g.state.objects[card as usize].summoning_sick = false;
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    for id in [rural, shot] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
}
#[test]
fn scorpion_grants_deathtouch_to_another_own_creature_and_crawler_draws_on_death() {
    let p = Player::P1;
    let mut g = scenario(p);
    let crawler = cast_named(&mut g, "Spore Crawler");
    let scorpion = put(&mut g, p, "Toxic Scorpion", Zone::Hand);
    cast(&mut g, scorpion, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(scorpion),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(crawler),
        },
    );
    settle(&mut g);
    assert!(g.keywords(crawler).contains(Keywords::DEATHTOUCH));
    assert!(g.keywords(scorpion).contains(Keywords::DEATHTOUCH));
    let len = g.state.players[p.index()].library.len();
    g.move_object(crawler, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), len - 1);
}
