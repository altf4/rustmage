//! Khans green, artifact, fetch-land and Temur/Abzan interactions.
use crate::support::*;
use ChoiceColor::{Black, Blue, Green, Red, White};
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn field(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Battlefield)
}
fn spell(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    cast(g, id, target);
    id
}
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass)
}
fn end(g: &mut Game) {
    g.state.step = Step::End;
    g.give_priority();
    pass_pair(g)
}
fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn finish(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets)
    }
}
fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn use_ability(g: &mut Game, card: CardId, ability: u16, recipient: Option<CardId>) {
    act(g, activate(card, ability));
    if let Some(id) = recipient {
        act(g, target(id));
        finish(g)
    }
    pay(g)
}
fn cast_x(g: &mut Game, name: &str, value: u32) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseX { value });
    pay(g);
    settle(g);
    card
}
fn morph(g: &mut Game, name: &str) -> ObjectRef {
    let card = put(g, P, name, Zone::Hand);
    act(g, Action::AnnounceMorph { card });
    pay(g);
    let spell = g.observe(Q).face_down_spells[0];
    assert_eq!(spell.underlying, None);
    let card = spell.object.card;
    settle(g);
    assert_eq!(stats(g, card), (2, 2));
    assert_eq!(g.object_view(card).colors, 0);
    let object = g.object_ref(card);
    assert!(g.is_face_down(object));
    object
}
fn turn_up(g: &mut Game, object: ObjectRef, cost: ManaCost) {
    act(g, Action::BeginMorphFaceUp { object, cost });
    choose(g, |a| matches!(a, Action::PayFaceUp { .. }));
    assert!(!g.is_face_down(object));
    assert_eq!(g.object_ref(object.card), object);
}
fn optional(g: &mut Game, accept: bool) {
    act(g, Action::ChooseOptional { accept })
}
fn counters(g: &Game, id: CardId) -> u64 {
    g.counter_count(id, CounterKind::PlusOne)
}

#[test]
fn morph_costs_restore_the_printed_body_and_keywords_without_a_megamorph_bonus() {
    for (name, price, body, keywords) in [
        (
            "Woolly Loxodon",
            ManaCost::with_symbols(5, &[Green]),
            (6, 7),
            Keywords::NONE,
        ),
        (
            "Witness of the Ages",
            ManaCost::with_symbols(5, &[]),
            (4, 4),
            Keywords::NONE,
        ),
        (
            "Sagu Archer",
            ManaCost::with_symbols(4, &[Green]),
            (2, 5),
            Keywords::REACH,
        ),
        (
            "Abzan Guide",
            ManaCost::with_symbols(2, &[White, Black, Green]),
            (4, 4),
            Keywords::LIFELINK,
        ),
        (
            "Snowhorn Rider",
            ManaCost::with_symbols(2, &[Green, Blue, Red]),
            (5, 5),
            Keywords::TRAMPLE,
        ),
        (
            "Sagu Mauler",
            ManaCost::with_symbols(3, &[Green, Blue]),
            (6, 6),
            Keywords::TRAMPLE.union(Keywords::HEXPROOF),
        ),
    ] {
        let mut g = scenario(P);
        let object = morph(&mut g, name);
        let id = object.card;
        assert_eq!(g.keywords(id), Keywords::NONE, "{name}");
        assert_eq!(g.observe(Q).face_down_permanents[0].underlying, None);
        reject(
            &mut g,
            Action::BeginMorphFaceUp {
                object,
                cost: ManaCost::GREEN,
            },
        );
        turn_up(&mut g, object, price);
        assert_eq!(stats(&g, id), body, "{name}");
        assert_eq!(g.keywords(id), keywords, "{name}");
        assert_eq!(counters(&g, id), 0);
        assert_eq!(
            g.observe(Q)
                .objects
                .iter()
                .find(|o| o.id == id)
                .unwrap()
                .name,
            name
        );
    }
}

#[test]
fn a_revealed_green_card_pays_for_chargers_trample_and_stays_in_hand() {
    let mut g = scenario(P);
    let charger = morph(&mut g, "Temur Charger");
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let red = put(&mut g, P, "Shock", Zone::Hand);
    let green = put(&mut g, P, "Siege Rhino", Zone::Hand);
    let special = |reveal| Action::TurnFaceUpRevealing {
        object: charger,
        reveal,
    };
    let bad = special(g.object_ref(red));
    reject(&mut g, bad);
    let reveal = g.object_ref(green);
    g.state.players[P.index()].mana = [0; 6];
    act(&mut g, special(reveal));
    assert_eq!(stats(&g, charger.card), (3, 1));
    assert_eq!(g.observe(Q).known_hand, [reveal]);
    assert_eq!(g.object_view(green).zone, Zone::Hand);
    act(&mut g, target(other));
    finish(&mut g);
    settle(&mut g);
    assert!(g.keywords(other).contains(Keywords::TRAMPLE));
    assert!(!g.keywords(charger.card).contains(Keywords::TRAMPLE));
    end(&mut g);
    assert!(!g.keywords(other).contains(Keywords::TRAMPLE));
}

#[test]
fn smoke_teller_reveals_the_opposing_face_only_to_the_activator() {
    let mut g = scenario(P);
    let teller = field(&mut g, "Smoke Teller");
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Library);
    let entry = g
        .face_down_entry(g.object_ref(enemy), Q, FaceDownCause::Manifest, false)
        .unwrap();
    g.stage_entries(vec![entry], None);
    assert!(!g.advance_entries());
    let before = g.object_ref(enemy);
    assert_eq!(g.observe(P).face_down_permanents[0].underlying, None);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activate(teller, 0));
    g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
    act(&mut g, activate(teller, 0));
    reject(&mut g, target(teller));
    act(&mut g, target(enemy));
    finish(&mut g);
    pay(&mut g);
    assert_eq!(g.observe(P).face_down_permanents[0].underlying, None);
    settle(&mut g);
    assert_eq!(
        g.observe(P).face_down_permanents[0].underlying,
        Some(Card::HillGiant)
    );
    assert!(g.is_face_down(before));
    assert_eq!(stats(&g, enemy), (2, 2));
    assert!(!g.object_view(teller).tapped);
}

#[test]
fn pine_walker_untaps_itself_and_then_another_turned_creature() {
    let mut g = scenario(P);
    let pine = morph(&mut g, "Pine Walker");
    let bear = morph(&mut g, "Kin-Tree Warden");
    for id in [pine.card, bear.card] {
        g.state.objects[id as usize].tapped = true
    }
    turn_up(&mut g, pine, ManaCost::with_symbols(4, &[Green]));
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert!(!g.object_view(pine.card).tapped);
    assert!(g.object_view(bear.card).tapped);
    turn_up(&mut g, bear, ManaCost::GREEN);
    settle(&mut g);
    assert!(!g.object_view(bear.card).tapped);
    assert_eq!(stats(&g, bear.card), (1, 1));
    use_ability(&mut g, bear.card, 0, None);
    settle(&mut g);
    spell(&mut g, "Murder", Some(Target::Card(bear.card)));
    settle(&mut g);
    assert_eq!(g.object_ref(bear.card), bear);
    assert!(g.on_battlefield(bear.card) && g.object_view(bear.card).tapped);
}

#[test]
fn rattleclaw_produces_all_three_colors_on_reveal_and_one_when_tapped() {
    let mut g = scenario(P);
    let mystic = morph(&mut g, "Rattleclaw Mystic");
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    turn_up(&mut g, mystic, ManaCost::with_symbols(2, &[]));
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0, 1, 0, 1, 1, 0]);
    let mut g = scenario(P);
    let source = field(&mut g, "Rattleclaw Mystic");
    for c in ChoiceColor::ALL {
        let mut production = [0; 6];
        production[c.index()] = 1;
        let mut branch = g.clone();
        branch.state.players[0].mana = [0; 6];
        if matches!(c, Green | Blue | Red) {
            choose(
                &mut branch,
                |a| matches!(a,Action::ActivateMana{card,production:p,..} if *card==source && *p==production),
            );
            assert!(branch.object_view(source).tapped);
            assert_eq!(branch.state.players[0].mana, production);
        } else {
            assert!(!branch.legal_actions().iter().any(|a|matches!(a,Action::ActivateMana{card,production:p,..} if *card==source && *p==production)));
        }
    }
}

fn finish_search(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(g, Action::FinishSearch)
    }
}

#[test]
fn the_five_fetch_lands_pay_life_and_sacrifice_for_either_subtype_including_nonbasics() {
    for (land, first, second, dual, wrong) in [
        (
            "Flooded Strand",
            "Plains",
            "Island",
            "Hallowed Fountain",
            "Swamp",
        ),
        (
            "Polluted Delta",
            "Island",
            "Swamp",
            "Watery Grave",
            "Forest",
        ),
        (
            "Bloodstained Mire",
            "Swamp",
            "Mountain",
            "Blood Crypt",
            "Island",
        ),
        (
            "Wooded Foothills",
            "Mountain",
            "Forest",
            "Stomping Ground",
            "Plains",
        ),
        (
            "Windswept Heath",
            "Forest",
            "Plains",
            "Temple Garden",
            "Mountain",
        ),
    ] {
        let mut g = scenario(P);
        let fetch = field(&mut g, land);
        let options = [first, second, dual, wrong, "Evolving Wilds"]
            .map(|name| put(&mut g, P, name, Zone::Library));
        g.state.players[0].mana = [0; 6];
        let mut tapped = g.clone();
        tapped.state.objects[fetch as usize].tapped = true;
        reject(&mut tapped, activate(fetch, 0));
        use_ability(&mut g, fetch, 0, None);
        assert_eq!(g.state.players[0].life, 19, "{land}");
        assert_eq!(g.object_view(fetch).zone, Zone::Graveyard);
        pass_pair(&mut g);
        for &card in &options[3..] {
            reject(&mut g, Action::ChooseSearch { card });
        }
        for &card in &options[..3] {
            assert!(
                g.legal_actions().contains(&Action::ChooseSearch { card }),
                "{land}"
            );
        }
        let mut fail = g.clone();
        act(&mut fail, Action::FinishSearch);
        settle(&mut fail);
        assert!(
            options
                .iter()
                .all(|&card| fail.object_view(card).zone == Zone::Library)
        );
        for &card in &options[..2] {
            let mut take = g.clone();
            act(&mut take, Action::ChooseSearch { card });
            finish_search(&mut take);
            settle(&mut take);
            assert_eq!(take.object_view(card).zone, Zone::Battlefield);
            assert!(!take.object_view(card).tapped);
            assert_eq!(take.state.players[0].life, 19);
        }
    }
}

#[test]
fn seek_the_horizon_reveals_at_most_three_basics_and_accepts_none() {
    let mut g = scenario(P);
    let [a, b, c, d] =
        ["Plains", "Swamp", "Mountain", "Island"].map(|name| put(&mut g, P, name, Zone::Library));
    let nonbasic = put(&mut g, P, "Temple Garden", Zone::Library);
    spell(&mut g, "Seek the Horizon", None);
    pass_pair(&mut g);
    reject(&mut g, Action::ChooseSearch { card: nonbasic });
    let mut decline = g.clone();
    act(&mut decline, Action::FinishSearch);
    settle(&mut decline);
    assert_eq!(decline.object_view(a).zone, Zone::Library);
    for card in [a, b, c] {
        act(&mut g, Action::ChooseSearch { card })
    }
    assert!(
        !g.legal_actions()
            .contains(&Action::ChooseSearch { card: d })
    );
    finish_search(&mut g);
    settle(&mut g);
    for card in [a, b, c] {
        assert_eq!(g.object_view(card).zone, Zone::Hand);
        assert!(g.observe(Q).known_hand.contains(&g.object_ref(card)));
    }
    assert_eq!(g.object_view(d).zone, Zone::Library);
}

#[test]
fn trail_of_mystery_tracks_face_down_entry_and_bonuses_the_creature_that_turns_up() {
    let mut g = scenario(P);
    field(&mut g, "Trail of Mystery");
    let basic = put(&mut g, P, "Mountain", Zone::Library);
    let wrong = put(&mut g, P, "Windswept Heath", Zone::Library);
    let id = put(&mut g, P, "Woolly Loxodon", Zone::Hand);
    act(&mut g, Action::AnnounceMorph { card: id });
    pay(&mut g);
    let id = g.observe(Q).face_down_spells[0].object.card;
    pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    pass_pair(&mut g);
    let mut declined = g.clone();
    optional(&mut declined, false);
    settle(&mut declined);
    assert_eq!(declined.object_view(basic).zone, Zone::Library);
    optional(&mut g, true);
    reject(&mut g, Action::ChooseSearch { card: wrong });
    act(&mut g, Action::ChooseSearch { card: basic });
    finish_search(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(basic).zone, Zone::Hand);
    assert!(g.observe(Q).known_hand.contains(&g.object_ref(basic)));
    let object = g.object_ref(id);
    turn_up(&mut g, object, ManaCost::with_symbols(5, &[Green]));
    assert_eq!(stats(&g, id), (6, 7));
    settle(&mut g);
    assert_eq!(stats(&g, id), (8, 9));
    end(&mut g);
    assert_eq!(stats(&g, id), (6, 7));
}

#[test]
fn scales_changes_hydras_entry_and_turn_up_then_death_counts_its_last_counters() {
    for (hidden, n) in [(false, 4), (true, 6)] {
        let mut g = scenario(P);
        field(&mut g, "Hardened Scales");
        let hydra = if hidden {
            let host = morph(&mut g, "Hooded Hydra");
            turn_up(&mut g, host, ManaCost::with_symbols(3, &[Green, Green]));
            settle(&mut g);
            host.card
        } else {
            cast_x(&mut g, "Hooded Hydra", 3)
        };
        assert_eq!(counters(&g, hydra), n);
        assert_eq!(stats(&g, hydra), (i128::from(n), i128::from(n)));
        spell(&mut g, "Murder", Some(Target::Card(hydra)));
        settle(&mut g);
        assert_eq!(g.object_view(hydra).zone, Zone::Graveyard);
        let observed = g.observe(Q);
        let tokens = observed
            .objects
            .iter()
            .filter(|o| o.is_token() && o.zone == Zone::Battlefield)
            .collect::<Vec<_>>();
        assert_eq!(tokens.len() as u64, n);
        for token in tokens {
            assert_eq!(token.card, Card::from_name("@token/ktk-snake").unwrap());
            assert_eq!(
                (token.power, token.toughness, token.colors, token.controller),
                (1, 1, colors::GREEN, P)
            );
            assert_eq!(token.keywords, Keywords::NONE);
        }
    }
}

#[test]
fn outlast_grants_follow_creature_controller_and_live_plus_one_counters() {
    for (name, mana, keyword) in [
        ("Longshot Squad", [0, 0, 0, 0, 1, 1], Keywords::REACH),
        ("Tuskguard Captain", [0, 0, 0, 0, 1, 0], Keywords::TRAMPLE),
    ] {
        let mut g = scenario(P);
        let source = field(&mut g, name);
        let ally = field(&mut g, "Grizzly Bears");
        let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        for id in [ally, enemy] {
            g.add_counter(id, CounterKind::PlusOne, 1);
        }
        assert!(!g.keywords(source).contains(keyword));
        assert!(g.keywords(ally).contains(keyword));
        assert!(!g.keywords(enemy).contains(keyword));
        let mut combat = g.clone();
        combat.state.step = Step::BeginCombat;
        reject(&mut combat, activate(source, 0));
        g.state.players[0].mana = mana;
        use_ability(&mut g, source, 0, None);
        assert!(g.object_view(source).tapped);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(counters(&g, source), 0);
        settle(&mut g);
        assert_eq!(counters(&g, source), 1);
        assert!(g.keywords(source).contains(keyword));
        g.change_controller(g.object_ref(ally), Q);
        assert!(!g.keywords(ally).contains(keyword));
        g.change_controller(g.object_ref(source), Q);
        assert!(g.keywords(enemy).contains(keyword));
    }
}

#[test]
fn incremental_growth_needs_three_distinct_targets_and_scales_only_own_creatures() {
    let mut g = scenario(P);
    field(&mut g, "Hardened Scales");
    let a = field(&mut g, "Grizzly Bears");
    let b = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let card = put(&mut g, P, "Incremental Growth", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card });
    let c = field(&mut g, "Hill Giant");
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, target(a));
    reject(&mut g, target(a));
    act(&mut g, target(b));
    reject(&mut g, target(b));
    act(&mut g, target(c));
    finish(&mut g);
    pay(&mut g);
    let mut partial = g.clone();
    partial.move_object(a, Zone::Hand);
    settle(&mut partial);
    assert_eq!((counters(&partial, b), counters(&partial, c)), (2, 4));
    settle(&mut g);
    assert_eq!([a, b, c].map(|id| counters(&g, id)), [2, 2, 4]);
}

#[test]
fn armament_corps_allocates_two_counters_to_itself_or_shares_with_one_ally() {
    for split in [false, true] {
        let mut g = scenario(P);
        let ally = field(&mut g, "Bear Cub");
        let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let corps = spell(&mut g, "Armament Corps", None);
        pass_pair(&mut g);
        reject(&mut g, target(enemy));
        act(&mut g, target(corps));
        if split {
            act(&mut g, target(ally));
        }
        finish(&mut g);
        reject(&mut g, Action::AllocateTargetAmount { amount: 0 });
        if split {
            for _ in 0..2 {
                act(&mut g, Action::AllocateTargetAmount { amount: 1 });
            }
        } else {
            act(&mut g, Action::AllocateTargetAmount { amount: 2 });
        }
        settle(&mut g);
        assert_eq!(
            (counters(&g, corps), counters(&g, ally)),
            if split { (1, 1) } else { (2, 0) }
        );
    }
}

fn attack(g: &mut Game, card: CardId) {
    g.state.step = Step::BeginCombat;
    pass_pair(g);
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
}

#[test]
fn the_heir_checks_ferocious_at_attack_and_resolution() {
    let mut g = scenario(P);
    let heir = field(&mut g, "Heir of the Wilds");
    assert!(g.keywords(heir).contains(Keywords::DEATHTOUCH));
    let mut empty = g.clone();
    attack(&mut empty, heir);
    assert!(empty.state.stack.is_empty());
    let large = field(&mut g, "Siege Rhino");
    attack(&mut g, heir);
    assert_eq!(g.state.stack.len(), 1);
    let mut weak = g.clone();
    weak.move_object(large, Zone::Exile);
    settle(&mut weak);
    settle(&mut g);
    assert_eq!(stats(&weak, heir), (2, 2));
    assert_eq!(stats(&g, heir), (3, 3));
}

#[test]
fn roar_forces_each_able_blocker_and_checks_power_on_resolution() {
    for ferocious in [false, true] {
        let mut g = scenario(P);
        let lure = field(&mut g, "Bear Cub");
        let enabler = field(&mut g, "Siege Rhino");
        let [a, b, tapped] = ["Hill Giant", "Grizzly Bears", "Bear Cub"]
            .map(|name| put(&mut g, Q, name, Zone::Battlefield));
        g.state.objects[tapped as usize].tapped = true;
        spell(&mut g, "Roar of Challenge", Some(Target::Card(lure)));
        if !ferocious {
            g.move_object(enabler, Zone::Exile);
        }
        settle(&mut g);
        assert_eq!(
            g.keywords(lure).contains(Keywords::INDESTRUCTIBLE),
            ferocious
        );
        attack(&mut g, lure);
        pass_pair(&mut g);
        let block = |blocker| Action::Block {
            blocker,
            attacker: lure,
        };
        reject(&mut g, block(tapped));
        reject(&mut g, Action::FinishBlockers);
        act(&mut g, block(a));
        reject(&mut g, Action::FinishBlockers);
        act(&mut g, block(b));
        assert!(g.legal_actions().contains(&Action::FinishBlockers));
    }
}

#[test]
fn towershell_returns_tapped_and_attacking_next_turn_and_islandwalk_affects_blockers() {
    for island in [false, true] {
        let mut g = scenario(P);
        let turtle = field(&mut g, "Meandering Towershell");
        let blocker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        if island {
            put(&mut g, Q, "Island", Zone::Battlefield);
        }
        attack(&mut g, turtle);
        settle(&mut g);
        assert_eq!(g.object_view(turtle).zone, Zone::Exile);
        assert!(g.state.attackers.is_empty());
        g.add_extra_turn(P, false);
        end(&mut g);
        assert_eq!(g.state.active, P);
        g.state.step = Step::BeginCombat;
        pass_pair(&mut g);
        act(&mut g, Action::FinishAttackers);
        assert_eq!(g.object_view(turtle).zone, Zone::Exile);
        settle(&mut g);
        assert!(g.object_view(turtle).tapped);
        assert_eq!(g.state.attackers[0].card, turtle);
        assert!(!g.state.players[0].attacked_this_turn);
        pass_pair(&mut g);
        assert_eq!(
            g.legal_actions().contains(&Action::Block {
                blocker,
                attacker: turtle
            }),
            !island
        );
    }
}

#[test]
fn nexus_replaces_its_own_graveyard_move_and_a_second_nexus_skips_the_extra_turn() {
    for other in [false, true] {
        let mut g = scenario(P);
        let nexus = field(&mut g, "Ugin's Nexus");
        if other {
            put(&mut g, Q, "Ugin's Nexus", Zone::Battlefield);
        }
        g.sacrifice_batch(&[(P, nexus)]);
        assert_eq!(g.object_view(nexus).zone, Zone::Exile);
        assert_eq!(g.state.turn_schedule.as_ref().unwrap().pending.len(), 1);
        end(&mut g);
        assert_eq!(g.state.active, if other { Q } else { P });
        assert_eq!(g.state.turn, 4);
    }
}

#[test]
fn ghostfire_blade_discounts_a_morph_and_keeps_its_bonus_after_turn_up() {
    let mut g = scenario(P);
    let item = field(&mut g, "Ghostfire Blade");
    let colored = field(&mut g, "Hill Giant");
    let hidden = morph(&mut g, "Kin-Tree Warden");
    let mut normal = g.clone();
    normal.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    use_ability(&mut normal, item, 0, Some(colored));
    settle(&mut normal);
    assert_eq!(normal.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&normal, colored), (5, 5));
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    act(&mut g, activate(item, 0));
    reject(&mut g, target(colored));
    act(&mut g, target(hidden.card));
    finish(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&g, hidden.card), (4, 4));
    g.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    turn_up(&mut g, hidden, ManaCost::GREEN);
    assert_eq!(stats(&g, hidden.card), (3, 3));
    assert_eq!(g.object_view(item).attached_to, Some(hidden));
}

#[test]
fn dragon_throne_uses_the_departed_bearers_power_and_boosts_only_other_allies() {
    let mut g = scenario(P);
    let item = field(&mut g, "Dragon Throne of Tarkir");
    let bearer = field(&mut g, "Hill Giant");
    let ally = field(&mut g, "Grizzly Bears");
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 5];
    use_ability(&mut g, item, 0, Some(bearer));
    settle(&mut g);
    assert!(g.keywords(bearer).contains(Keywords::DEFENDER));
    let grantor = g.object_ref(item);
    act(
        &mut g,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 1,
        },
    );
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(bearer).tapped && !g.object_view(item).tapped);
    g.add_counter(bearer, CounterKind::PlusOne, 1);
    let mut departed = g.clone();
    departed.move_object(bearer, Zone::Graveyard);
    for game in [&mut g, &mut departed] {
        settle(game);
        assert_eq!(stats(game, ally), (6, 6));
        assert!(game.keywords(ally).contains(Keywords::TRAMPLE));
        assert_eq!(stats(game, enemy), (2, 2));
        assert!(!game.keywords(enemy).contains(Keywords::TRAMPLE));
    }
    assert_eq!(stats(&g, bearer), (4, 4));
    assert!(!g.keywords(bearer).contains(Keywords::TRAMPLE));
    end(&mut g);
    assert_eq!(stats(&g, ally), (2, 2));
}

#[test]
fn purse_must_pay_a_gem_and_stops_both_attack_and_block() {
    for enemy in [false, true] {
        let mut g = scenario(P);
        let own = field(&mut g, "Grizzly Bears");
        let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let purse = cast_x(&mut g, "Briber's Purse", 2);
        assert_eq!(g.counter_count(purse, CounterKind::Gem), 2);
        g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut g, activate(purse, 0));
        act(
            &mut g,
            Action::AnnounceActivate {
                card: purse,
                ability: 0,
                counter_payment: Counters::of(CounterKind::Gem, 1),
            },
        );
        act(&mut g, target(if enemy { foe } else { own }));
        finish(&mut g);
        pay(&mut g);
        assert!(g.object_view(purse).tapped);
        assert_eq!(g.counter_count(purse, CounterKind::Gem), 1);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        settle(&mut g);
        if enemy {
            attack(&mut g, own);
            pass_pair(&mut g);
            reject(
                &mut g,
                Action::Block {
                    blocker: foe,
                    attacker: own,
                },
            );
        } else {
            g.state.step = Step::BeginCombat;
            pass_pair(&mut g);
            reject(&mut g, Action::Attack { card: own });
        }
    }
}

#[test]
fn cranial_archive_is_exiled_as_cost_and_shuffles_only_the_target_before_the_draw() {
    let mut g = scenario(P);
    let artifact = field(&mut g, "Cranial Archive");
    let own = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
    let top = put(&mut g, P, "Island", Zone::Library);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    act(&mut g, activate(artifact, 0));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    finish(&mut g);
    pay(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Exile);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    assert_eq!(g.object_view(enemy).zone, Zone::Library);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn tomb_produces_colorless_or_counts_morphs_and_colorless_creatures_on_resolution() {
    let mut g = scenario(P);
    let tomb = field(&mut g, "Tomb of the Spirit Dragon");
    let mut mana = g.clone();
    mana.state.players[0].mana = [0; 6];
    choose(
        &mut mana,
        |a| matches!(a,Action::TapMana{card}|Action::ActivateMana{card,..} if *card==tomb),
    );
    assert_eq!(mana.state.players[0].mana, [0, 0, 0, 0, 0, 1]);
    assert!(mana.object_view(tomb).tapped);
    field(&mut g, "Witness of the Ages");
    field(&mut g, "Hill Giant");
    put(&mut g, Q, "Witness of the Ages", Zone::Battlefield);
    let hidden = morph(&mut g, "Kin-Tree Warden");
    g.state.players[0].mana = [0, 0, 0, 0, 1, 2];
    use_ability(&mut g, tomb, 1, None);
    assert!(g.object_view(tomb).tapped);
    let mut revealed = g.clone();
    revealed.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    turn_up(&mut revealed, hidden, ManaCost::GREEN);
    settle(&mut revealed);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    assert_eq!(revealed.state.players[0].life, 21);
}

#[test]
fn become_immense_delves_five_cards_but_still_needs_green() {
    let mut g = scenario(P);
    let creature = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let fuel = ["Shock", "Island", "Mountain", "Hill Giant", "Opt"]
        .map(|name| put(&mut g, P, name, Zone::Graveyard));
    let card = put(&mut g, P, "Become Immense", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card });
    g.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, target(creature));
    finish(&mut g);
    act(&mut g, Action::BeginDelve);
    act(&mut g, Action::ChooseCastCost { clause: 0 });
    for id in fuel {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseDelver { object });
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(
        fuel.into_iter()
            .all(|id| g.object_view(id).zone == Zone::Exile)
    );
    assert_eq!(stats(&g, creature), (8, 8));
    end(&mut g);
    assert_eq!(stats(&g, creature), (2, 2));
}

#[test]
fn see_the_unwritten_reveals_eight_and_puts_up_to_two_creatures_into_play() {
    for amount in [0, 1, 2] {
        let mut g = scenario(P);
        let enabler = field(&mut g, "Witness of the Ages");
        let ninth = put(&mut g, P, "Hill Giant", Zone::Library);
        let top = [
            "Forest",
            "Bear Cub",
            "Grizzly Bears",
            "Island",
            "Opt",
            "Shock",
            "Llanowar Elves",
            "Murder",
        ]
        .map(|name| put(&mut g, P, name, Zone::Library));
        spell(&mut g, "See the Unwritten", None);
        if amount != 2 {
            g.move_object(enabler, Zone::Hand);
        }
        pass_pair(&mut g);
        for card in [ninth, top[0], top[7]] {
            reject(&mut g, Action::SelectLibrary { card })
        }
        for &card in &top[1..1 + amount] {
            act(&mut g, Action::SelectLibrary { card })
        }
        if amount > 0 {
            assert!(
                !g.legal_actions()
                    .contains(&Action::SelectLibrary { card: top[6] })
            );
        }
        if g.legal_actions().contains(&Action::FinishLibrarySelection) {
            act(&mut g, Action::FinishLibrarySelection);
        }
        settle(&mut g);
        assert_eq!(g.object_view(ninth).zone, Zone::Library);
        for &id in &top {
            assert_eq!(
                g.object_view(id).zone,
                if top[1..1 + amount].contains(&id) {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}

#[test]
fn altar_mills_each_other_permanent_including_the_bear_but_ignores_itself() {
    let mut g = scenario(P);
    let [first, second, third] =
        ["Mountain", "Island", "Swamp"].map(|name| put(&mut g, Q, name, Zone::Library));
    spell(&mut g, "Altar of the Brood", None);
    settle(&mut g);
    assert_eq!(g.object_view(third).zone, Zone::Library);
    let companion = spell(&mut g, "Bear's Companion", None);
    pass_pair(&mut g);
    while g
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PutTrigger { .. }))
    {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(stats(&g, companion), (2, 2));
    let public = g.observe(Q);
    let bears: Vec<_> = public
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.is_token())
        .collect();
    assert_eq!(bears.len(), 1);
    assert_eq!(bears[0].card, Card::from_catalogue_id(5708));
    assert_eq!(
        (bears[0].power, bears[0].toughness, bears[0].colors),
        (4, 4, colors::GREEN)
    );
    assert_eq!(g.object_view(first).zone, Zone::Library);
    for id in [second, third] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[0].library.len(), 8);
}

#[test]
fn temur_ascendancy_gives_haste_and_only_offers_a_draw_for_four_power() {
    let mut g = scenario(P);
    let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    field(&mut g, "Temur Ascendancy");
    let small = spell(&mut g, "Hill Giant", None);
    settle(&mut g);
    assert!(g.keywords(small).contains(Keywords::HASTE));
    assert!(!g.keywords(enemy).contains(Keywords::HASTE));
    let large = spell(&mut g, "Witness of the Ages", None);
    pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.keywords(large).contains(Keywords::HASTE));
    g.move_object(large, Zone::Graveyard);
    pass_pair(&mut g);
    let mut skip = g.clone();
    optional(&mut skip, false);
    settle(&mut skip);
    assert_eq!(skip.state.players[0].cards_drawn_this_turn, 0);
    optional(&mut g, true);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn knuckleblade_limits_only_the_pump_and_can_bounce_in_response() {
    let mut g = scenario(P);
    let ogre = spell(&mut g, "Savage Knuckleblade", None);
    settle(&mut g);
    assert_eq!(stats(&g, ogre), (4, 4));
    assert!(!g.keywords(ogre).contains(Keywords::HASTE));
    g.state.players[0].mana = [0, 1, 0, 2, 2, 6];
    use_ability(&mut g, ogre, 2, None);
    settle(&mut g);
    assert!(g.keywords(ogre).contains(Keywords::HASTE));
    use_ability(&mut g, ogre, 0, None);
    reject(&mut g, activate(ogre, 0));
    let mut bounce = g.clone();
    use_ability(&mut bounce, ogre, 1, None);
    settle(&mut bounce);
    assert_eq!(bounce.object_view(ogre).zone, Zone::Hand);
    settle(&mut g);
    assert_eq!(stats(&g, ogre), (6, 6));
    reject(&mut g, activate(ogre, 0));
    assert!(g.legal_actions().contains(&activate(ogre, 2)));
    end(&mut g);
    assert_eq!(stats(&g, ogre), (4, 4));
    assert!(!g.keywords(ogre).contains(Keywords::HASTE));
}

#[test]
fn rhino_drains_three_and_flayer_counts_itself_and_the_rhino_in_a_mass_death() {
    let mut g = scenario(P);
    let flayer = field(&mut g, "Sultai Flayer");
    field(&mut g, "Hill Giant");
    put(&mut g, Q, "Siege Rhino", Zone::Battlefield);
    let rhino = spell(&mut g, "Siege Rhino", None);
    settle(&mut g);
    assert_eq!(stats(&g, rhino), (4, 5));
    assert!(g.keywords(rhino).contains(Keywords::TRAMPLE));
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (23, 17));
    spell(&mut g, "Day of Judgment", None);
    pass_pair(&mut g);
    while g
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PutTrigger { .. }))
    {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.object_view(flayer).zone, Zone::Graveyard);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (31, 17));
}

#[test]
fn windstorm_deals_x_to_flyers_on_both_sides_but_reach_is_safe() {
    let mut g = scenario(P);
    let flyer = field(&mut g, "Serra Angel");
    let ground = field(&mut g, "Sagu Archer");
    let enemy = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
    cast_x(&mut g, "Windstorm", 2);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.object_view(flyer).damage, 2);
    assert_eq!(g.object_view(ground).damage, 0);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 20));
}
