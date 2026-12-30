//! Green and multicolor Shadows over Innistrad interactions.
use crate::support::*;
use rustmage::Card;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const WOLF: Card = Card::from_catalogue_id(5412);
const CLUE: Card = Card::from_catalogue_id(5296);
const SOLDIER: Card = Card::from_catalogue_id(5241);

fn soi(g: &mut Game, p: Player, name: &str, zone: Zone) -> CardId {
    let card = Card::from_name(name).unwrap_or_else(|| panic!("missing {name}"));
    spawn(g, p, card, zone)
}

fn play(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let p = g.actor().unwrap();
    let id = soi(g, p, name, Zone::Hand);
    cast(g, id, target);
    id
}

fn step(g: &mut Game, s: Step) {
    g.begin_step(s);
    g.prepare_triggers();
}

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(g: &mut Game, t: Target) {
    act(g, Action::ChooseTarget { target: t });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn finish_payment(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn activate(g: &mut Game, id: CardId, n: u16) {
    act(g, ability(id, n));
    finish_payment(g);
}

fn tokens(g: &Game, card: Card) -> Vec<CardId> {
    g.controlled_token_ids(P)
        .filter(|&id| g.object_view(id).card == card)
        .collect()
}

fn branch(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let p = g.actor().unwrap();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut child = g.clone();
    child.apply_index(p, g.revision(), index).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), child.snapshot());
    child.restore(&before).unwrap();
    assert_eq!(child.snapshot(), before);
}

fn three_types(g: &mut Game) {
    put(g, P, "Wicker Witch", Zone::Graveyard);
    put(g, P, "Forest", Zone::Graveyard);
    put(g, Q, "Shock", Zone::Graveyard);
}

fn delirium(g: &mut Game) -> CardId {
    three_types(g);
    put(g, P, "Shock", Zone::Graveyard)
}

#[test]
fn altered_ego_ignores_cancel_and_adds_x_only_when_it_copies() {
    let mut g = scenario(P);
    let model = put(&mut g, Q, "Walking Ballista", Zone::Battlefield);
    g.add_counter(model, CounterKind::PlusOne, 2);
    let copy = soi(&mut g, P, "Altered Ego", Zone::Hand);
    g.state.players[0].mana = [0, 1, 0, 0, 1, 5];
    act(&mut g, Action::AnnounceCast { card: copy });
    act(&mut g, Action::ChooseX { value: 3 });
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    act(&mut g, Action::Pass);
    let cancel = put(&mut g, Q, "Cancel", Zone::Hand);
    cast(&mut g, cancel, Some(Target::Spell(copy)));
    passes(&mut g);
    assert_eq!(g.object_view(copy).zone, Zone::Stack);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseEntryCopy { object: None });
    assert_eq!(decline.object_view(copy).zone, Zone::Graveyard);
    let object = Some(g.object_ref(model));
    branch(&mut g, Action::ChooseEntryCopy { object });
    assert_eq!(g.object_view(copy).name(), "Walking Ballista");
    assert_eq!(g.object_mana_value(copy), 0);
    assert_eq!(g.counter_count(copy, CounterKind::PlusOne), 3);
    assert_eq!(g.counter_count(model, CounterKind::PlusOne), 2);
}

#[test]
fn anguished_unmaking_exiles_only_nonlands_and_loses_life_on_resolution() {
    let mut g = scenario(Q);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let enchantment = put(&mut g, P, "Doubling Season", Zone::Battlefield);
    let spell = soi(&mut g, Q, "Anguished Unmaking", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target(&mut g, Target::Card(enchantment));
    pay(&mut g);
    let mut moved = g.clone();
    moved.move_object(enchantment, Zone::Hand);
    settle(&mut moved);
    assert_eq!(moved.state.players[1].life, 20);
    settle(&mut g);
    assert_eq!(g.object_view(enchantment).zone, Zone::Exile);
    assert_eq!(g.state.players[1].life, 17);
    assert_eq!(g.state.players[1].damage_received_this_turn, 0);
}

#[test]
fn arlinn_transforms_in_place_and_her_emblem_lets_a_fresh_wolf_deal_damage() {
    let mut g = scenario(P);
    let id = play(&mut g, "Arlinn Kord", None);
    settle(&mut g);
    let original = g.object_ref(id);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    for chosen in [false, true] {
        let mut buff = g.clone();
        act(&mut buff, ability(id, 0));
        if chosen {
            target(&mut buff, Target::Card(bear));
        } else {
            act(&mut buff, Action::FinishTargets);
        }
        finish_payment(&mut buff);
        settle(&mut buff);
        assert_eq!(buff.counter_count(id, CounterKind::Loyalty), 4);
        assert_eq!(stats(&buff, bear), if chosen { (4, 4) } else { (2, 2) });
        assert_eq!(
            buff.keywords(bear)
                .contains(Keywords::HASTE.union(Keywords::VIGILANCE)),
            chosen
        );
        buff.finish_cleanup();
        assert_eq!(stats(&buff, bear), (2, 2));
    }
    activate(&mut g, id, 1);
    settle(&mut g);
    assert_eq!(g.object_ref(id), original);
    assert_eq!(g.object_view(id).name(), "Arlinn, Embraced by the Moon");
    assert_eq!(g.counter_count(id, CounterKind::Loyalty), 3);
    reject(&mut g, ability(id, 0));
    let [wolf] = tokens(&g, WOLF)[..] else {
        panic!("expected a single Wolf")
    };
    assert_eq!(stats(&g, wolf), (2, 2));
    assert_eq!(g.object_view(wolf).colors, colors::GREEN);
    g.finish_cleanup();
    g.finish_cleanup();
    step(&mut g, Step::Main1);
    let mut pump = g.clone();
    activate(&mut pump, id, 0);
    settle(&mut pump);
    assert_eq!(stats(&pump, wolf), (3, 3));
    assert!(pump.keywords(wolf).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&pump, bear), (2, 2));
    pump.finish_cleanup();
    assert_eq!(stats(&pump, wolf), (2, 2));
    let mut emblem = g.clone();
    emblem.add_counter(id, CounterKind::Loyalty, 3);
    activate(&mut emblem, id, 2);
    settle(&mut emblem);
    assert_eq!(emblem.object_view(id).zone, Zone::Graveyard);
    let grantor = emblem
        .observe(Q)
        .objects
        .into_iter()
        .find(|o| o.zone == Zone::Command && o.card == Card::from_catalogue_id(18324))
        .unwrap()
        .reference;
    let source = emblem.create_token_batch_capture(P, WOLF, 1, false, None, true)[0];
    assert!(emblem.keywords(source.card).contains(Keywords::HASTE));
    assert!(!emblem.keywords(bear).contains(Keywords::HASTE));
    branch(
        &mut emblem,
        Action::AnnounceCreatureGrant {
            source,
            grantor,
            ability: 0,
        },
    );
    target(&mut emblem, Target::Player(Q));
    finish_payment(&mut emblem);
    assert!(emblem.object_view(source.card).tapped);
    settle(&mut emblem);
    assert_eq!(emblem.state.players[1].life, 18);
    act(&mut g, ability(id, 1));
    target(&mut g, Target::Player(Q));
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(g.object_ref(id), original);
    assert_eq!(g.object_view(id).name(), "Arlinn Kord");
    assert_eq!(g.state.players[1].life, 17);
    assert_eq!(g.counter_count(id, CounterKind::Loyalty), 2);
}

#[test]
fn autumnal_gloom_and_cult_observe_only_a_completed_nonhuman_creature_transform() {
    let mut g = scenario(P);
    let gloom = soi(&mut g, P, "Autumnal Gloom", Zone::Battlefield);
    soi(&mut g, P, "Cult of the Waxing Moon", Zone::Battlefield);
    three_types(&mut g);
    let top = put(&mut g, P, "Shock", Zone::Library);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 0];
    activate(&mut g, gloom, 0);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let before = g.object_ref(gloom);
    step(&mut g, Step::End);
    let mut removed = g.clone();
    removed.move_object(top, Zone::Exile);
    settle(&mut removed);
    assert_eq!(removed.object_view(gloom).name(), "Autumnal Gloom");
    assert!(tokens(&removed, WOLF).is_empty());
    settle(&mut g);
    assert_eq!(g.object_ref(gloom), before);
    assert_eq!(g.object_view(gloom).name(), "Ancient of the Equinox");
    assert_eq!(stats(&g, gloom), (4, 4));
    assert!(
        g.keywords(gloom)
            .contains(Keywords::TRAMPLE.union(Keywords::HEXPROOF))
    );
    assert_eq!(tokens(&g, WOLF).len(), 1);
}

#[test]
fn patrol_investigates_on_creature_damage_and_uses_only_its_controllers_clue_payments() {
    let mut g = scenario(P);
    let patrol = soi(&mut g, P, "Briarbridge Patrol", Zone::Battlefield);
    let victim = put(&mut g, Q, "Giant Spider", Zone::Battlefield);
    let bite = put(&mut g, P, "Rabid Bite", Zone::Hand);
    announce(&mut g, bite, &[Target::Card(patrol), Target::Card(victim)]);
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 3);
    assert_eq!(tokens(&g, CLUE).len(), 1);
    assert!(g.state.players[0].turn_facts.investigated);
    g.create_tokens(P, CLUE, 2, false);
    let land = put(&mut g, P, "Mountain", Zone::Hand);
    let creature = put(&mut g, P, "Hill Giant", Zone::Hand);
    for (i, id) in tokens(&g, CLUE).into_iter().enumerate() {
        activate(&mut g, id, 0);
        settle(&mut g);
        if i == 1 {
            let mut short = g.clone();
            step(&mut short, Step::End);
            assert!(short.state.stack.is_empty());
        }
    }
    step(&mut g, Step::End);
    passes(&mut g);
    assert!(g.observe(Q).effect_choice.is_none());
    let object = g.object_ref(land);
    reject(&mut g, Action::PutHandCreature { object });
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineHandEntry);
    assert_eq!(decline.object_view(creature).zone, Zone::Hand);
    let object = g.object_ref(creature);
    branch(&mut g, Action::PutHandCreature { object });
    assert!(g.on_battlefield(creature));
}

#[test]
fn crawling_sensation_mills_only_if_accepted_and_rewards_only_the_first_land_batch() {
    let mut g = scenario(P);
    soi(&mut g, P, "Crawling Sensation", Zone::Battlefield);
    let gloom = soi(&mut g, P, "Autumnal Gloom", Zone::Battlefield);
    let top = [(); 2].map(|_| put(&mut g, P, "Island", Zone::Library));
    step(&mut g, Step::Upkeep);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.top_library_card(P), Some(top[1]));
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    for id in top {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    activate(&mut g, gloom, 0);
    settle(&mut g);
    let [insect] = tokens(&g, Card::from_catalogue_id(5249))[..] else {
        panic!("expected one Insect for the first batch")
    };
    assert_eq!(stats(&g, insect), (1, 1));
    assert_eq!(g.object_view(insect).colors, colors::GREEN);
}

#[test]
fn cryptolith_rite_grants_payment_mana_only_to_ready_controlled_creatures() {
    let mut g = scenario(P);
    let rite = soi(&mut g, P, "Cryptolith Rite", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let sick = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, sick, None);
    settle(&mut g);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let grantor = g.object_ref(rite);
    let tap = |card| Action::TapGrantedMana {
        card,
        grantor,
        production: [0, 0, 0, 1, 0, 0],
    };
    g.state.players[0].mana = [0; 6];
    for id in [rite, sick, enemy] {
        reject(&mut g, tap(id));
    }
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: shock });
    target(&mut g, Target::Player(Q));
    branch(&mut g, tap(bear));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(bear).tapped);
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn cultivator_makes_black_or_green_and_watches_only_its_controllers_delirium() {
    let mut g = scenario(P);
    let unit = soi(&mut g, P, "Deathcap Cultivator", Zone::Battlefield);
    three_types(&mut g);
    assert!(!g.keywords(unit).contains(Keywords::DEATHTOUCH));
    let fourth = put(&mut g, P, "Shock", Zone::Graveyard);
    assert!(g.keywords(unit).contains(Keywords::DEATHTOUCH));
    g.move_object(fourth, Zone::Exile);
    assert!(!g.keywords(unit).contains(Keywords::DEATHTOUCH));
    for i in 0..6 {
        let mut b = g.clone();
        b.state.players[0].mana = [0; 6];
        let mut production = [0; 6];
        production[i] = 1;
        let tap = Action::ActivateMana {
            card: unit,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production,
        };
        if [2, 4].contains(&i) {
            act(&mut b, tap);
            assert_eq!(b.state.players[0].mana, production);
        } else {
            reject(&mut b, tap);
        }
    }
}

fn begin_attacks(g: &mut Game) {
    step(g, Step::BeginCombat);
    passes(g);
}

#[test]
fn delirious_blob_creates_an_attacking_ooze_with_its_own_defender() {
    let mut g = scenario(P);
    let blob = soi(&mut g, P, "Inexorable Blob", Zone::Battlefield);
    let walker = put(&mut g, Q, "Mu Yanling, Sky Dancer", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let fourth = delirium(&mut g);
    begin_attacks(&mut g);
    act(&mut g, Action::Attack { card: blob });
    act(&mut g, Action::FinishAttackers);
    let mut short = g.clone();
    short.move_object(fourth, Zone::Exile);
    settle(&mut short);
    assert!(short.controlled_token_ids(P).next().is_none());
    passes(&mut g);
    let defender = CombatDefender::Planeswalker(g.object_ref(walker));
    branch(&mut g, Action::ChooseMobilizeDefender { defender });
    let [ooze] = tokens(&g, Card::from_catalogue_id(18323))[..] else {
        panic!("missing Ooze")
    };
    assert_eq!(stats(&g, ooze), (3, 3));
    assert!(!g.object_view(ooze).card.has_rules_abilities());
    assert_eq!(g.object_view(ooze).colors, colors::GREEN);
    assert!(g.object_view(ooze).tapped && g.has_subtype(ooze, "Ooze"));
    assert!(
        g.state
            .attackers
            .iter()
            .any(|a| a.card == ooze && a.defender == Some(defender))
    );
    assert_eq!(g.state.attackers.len(), 2);
}

#[test]
fn recruiter_privately_looks_at_three_orders_the_remainder_and_discounts_only_creatures() {
    let mut g = scenario(P);
    let id = soi(&mut g, P, "Duskwatch Recruiter", Zone::Battlefield);
    let first = put(&mut g, P, "Mountain", Zone::Library);
    let second = put(&mut g, P, "Shock", Zone::Library);
    let hit = put(&mut g, P, "Colossal Dreadmaw", Zone::Library);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 2];
    activate(&mut g, id, 0);
    passes(&mut g);
    assert_eq!(g.observe(P).library_selection.unwrap().remaining.len(), 3);
    assert!(g.observe(Q).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: second });
    branch(&mut g, Action::SelectLibrary { card: hit });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    let mut reverse = g.clone();
    for (b, order) in [(&mut g, [first, second]), (&mut reverse, [second, first])] {
        for card in order {
            let a = Action::OrderLibraryBottom { card };
            if b.legal_actions().contains(&a) {
                act(b, a);
            }
        }
        settle(b);
        assert_eq!(b.object_view(hit).zone, Zone::Hand);
        assert!(b.observe(Q).known_hand.contains(&b.object_ref(hit)));
    }
    assert_ne!(
        g.state.players[0].library[0],
        reverse.state.players[0].library[0]
    );
    g.finish_cleanup();
    g.prepare_triggers();
    settle(&mut g);
    g.finish_cleanup();
    g.prepare_triggers();
    settle(&mut g);
    step(&mut g, Step::Main1);
    assert_eq!(g.object_view(id).name(), "Krallenhorde Howler");
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    let rock = put(&mut g, P, "Mind Stone", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: rock });
    g.state.players[0].mana = [0, 0, 0, 0, 2, 3];
    cast(&mut g, hit, None);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn hermit_rewards_only_opposing_spells_during_its_controllers_turn() {
    for transformed in [false, true] {
        let mut g = scenario(P);
        soi(&mut g, P, "Hermit of the Natterknolls", Zone::Battlefield);
        if transformed {
            for _ in 0..2 {
                g.finish_cleanup();
                g.prepare_triggers();
                settle(&mut g);
            }
            step(&mut g, Step::Main1);
        }
        g.state.players[1].mana = [0, 0, 0, 1, 0, 0];
        act(&mut g, Action::Pass);
        let shock = put(&mut g, Q, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Player(P)));
        settle(&mut g);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if transformed { 2 } else { 1 }
        );
    }
}

#[test]
fn pacifist_counts_its_own_boosted_power_and_gloomwidow_can_block_only_fliers() {
    let mut g = scenario(P);
    let pacifist = soi(&mut g, P, "Lambholt Pacifist", Zone::Battlefield);
    let flier = put(&mut g, P, "Serra Angel", Zone::Battlefield);
    let spider = soi(&mut g, Q, "Gloomwidow", Zone::Battlefield);
    assert!(g.keywords(spider).contains(Keywords::REACH));
    let mut alone = g.clone();
    alone.move_object(flier, Zone::Hand);
    begin_attacks(&mut alone);
    reject(&mut alone, Action::Attack { card: pacifist });
    alone.add_counter(pacifist, CounterKind::PlusOne, 1);
    act(&mut alone, Action::Attack { card: pacifist });
    begin_attacks(&mut g);
    for card in [flier, pacifist] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            blocker: spider,
            attacker: pacifist,
        },
    );
    act(
        &mut g,
        Action::Block {
            blocker: spider,
            attacker: flier,
        },
    );
}

#[test]
fn fevered_visions_counts_after_the_draw_and_only_damages_opponents() {
    for (active, initial, expected) in [(P, 3, 20), (Q, 2, 20), (Q, 3, 18)] {
        let mut g = scenario(active);
        soi(&mut g, P, "Fevered Visions", Zone::Battlefield);
        for _ in 0..initial {
            put(&mut g, active, "Mountain", Zone::Hand);
        }
        step(&mut g, Step::End);
        settle(&mut g);
        assert_eq!(g.hand_count(active), initial + 1);
        assert_eq!(g.state.players[active.index()].life, expected);
        assert_eq!(
            g.state.players[active.other().index()].cards_drawn_this_turn,
            0
        );
    }
}

#[test]
fn fork_publicly_reveals_the_two_basics_before_the_caster_assigns_the_hand_card() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Mountain", Zone::Library);
    let other = put(&mut g, P, "Island", Zone::Library);
    let invalid = put(&mut g, P, "Breeding Pool", Zone::Library);
    play(&mut g, "Fork in the Road", None);
    passes(&mut g);
    reject(&mut g, Action::ChooseSearch { card: invalid });
    let rng = g.state.rng;
    for card in [land, other] {
        act(&mut g, Action::ChooseSearch { card });
    }
    act(&mut g, Action::FinishSearch);
    assert_eq!(g.actor(), Some(P));
    assert_eq!(g.observe(Q).zone_reveals.len(), 2);
    let object = g.object_ref(land);
    branch(&mut g, Action::ChooseSearchHand { object });
    settle(&mut g);
    assert!(g.observe(Q).known_hand.contains(&g.object_ref(land)));
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    assert_ne!(rng, g.state.rng);
}

#[test]
fn howlpack_boosts_live_hunt_damage_once_even_for_a_changeling() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let changeling = put(&mut g, P, "Universal Automaton", Zone::Battlefield);
    let werewolf = soi(&mut g, P, "Hinterland Logger", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Universal Automaton", Zone::Battlefield);
    let hunt = soi(&mut g, P, "Moonlight Hunt", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: hunt });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(changeling),
        },
    );
    target(&mut g, Target::Card(victim));
    pay(&mut g);
    play(&mut g, "Howlpack Resurgence", None);
    settle(&mut g);
    assert_eq!(stats(&g, changeling), (2, 2));
    assert_eq!(stats(&g, werewolf), (3, 2));
    assert_eq!(stats(&g, enemy), (1, 1));
    assert!(!g.keywords(enemy).contains(Keywords::TRAMPLE));
    for id in [changeling, werewolf] {
        assert!(g.keywords(id).contains(Keywords::TRAMPLE));
        assert_eq!(g.object_view(id).damage, 0);
    }
    assert_eq!(g.object_view(victim).damage, 5);
}

#[test]
fn werewolves_transform_on_a_quiet_turn_and_back_after_one_player_casts_twice() {
    for (front, back, initial, changed, trample) in [
        (
            "Duskwatch Recruiter",
            "Krallenhorde Howler",
            (2, 2),
            (3, 3),
            false,
        ),
        (
            "Hermit of the Natterknolls",
            "Lone Wolf of the Natterknolls",
            (2, 3),
            (3, 5),
            false,
        ),
        ("Hinterland Logger", "Timber Shredder", (2, 1), (4, 2), true),
        (
            "Lambholt Pacifist",
            "Lambholt Butcher",
            (3, 3),
            (4, 4),
            false,
        ),
        ("Solitary Hunter", "One of the Pack", (3, 4), (5, 6), false),
        (
            "Sage of Ancient Lore",
            "Werewolf of Ancient Hunger",
            (1, 1),
            (3, 3),
            true,
        ),
    ] {
        let mut g = scenario(P);
        let id = soi(&mut g, P, front, Zone::Battlefield);
        let before = g.object_ref(id);
        put(&mut g, P, "Forest", Zone::Hand);
        for _ in 0..2 {
            put(&mut g, Q, "Mountain", Zone::Hand);
        }
        assert_eq!(stats(&g, id), initial, "{front}");
        assert!(g.has_subtype(id, "Human") && g.has_subtype(id, "Werewolf"));
        g.finish_cleanup();
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.object_view(id).name(), back, "{front}");
        assert_eq!(stats(&g, id), changed, "{back}");
        assert_eq!(
            g.keywords(id).contains(Keywords::TRAMPLE),
            trample,
            "{back}"
        );
        assert_eq!(
            g.keywords(id).contains(Keywords::VIGILANCE),
            front == "Sage of Ancient Lore"
        );
        assert!(!g.has_subtype(id, "Human") && g.has_subtype(id, "Werewolf"));
        step(&mut g, Step::Main1);
        g.state.players[1].mana = [8; 6];
        for _ in 0..2 {
            let shock = put(&mut g, Q, "Shock", Zone::Hand);
            cast(&mut g, shock, Some(Target::Player(P)));
            settle(&mut g);
        }
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        g.finish_cleanup();
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.object_view(id).name(), front, "{back}");
        assert_eq!(g.object_ref(id), before);
        assert_eq!(stats(&g, id), initial);
    }
}

#[test]
fn sage_checks_the_hand_before_its_own_draw_trigger_resolves() {
    for stocked in [false, true] {
        let mut g = scenario(P);
        if stocked {
            put(&mut g, P, "Forest", Zone::Hand);
        }
        let id = play(&mut g, "Sage of Ancient Lore", None);
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        if stocked {
            assert_eq!(stats(&g, id), (2, 2));
        } else {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn partisan_triggers_for_an_opponents_instant_but_not_an_aura() {
    let mut g = scenario(P);
    let wolf = soi(&mut g, P, "Silverfur Partisan", Zone::Battlefield);
    let other = soi(&mut g, P, "Solitary Hunter", Zone::Battlefield);
    assert!(g.keywords(wolf).contains(Keywords::TRAMPLE));
    let aura = put(&mut g, P, "Holy Strength", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(wolf)));
    settle(&mut g);
    assert!(tokens(&g, WOLF).is_empty());
    act(&mut g, Action::Pass);
    let spell = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(other)));
    settle(&mut g);
    assert_eq!(tokens(&g, WOLF).len(), 1);
    assert_eq!(g.object_view(other).damage, 2);
}

#[test]
fn nahiri_can_decline_the_discard_and_rechecks_tapped_targets() {
    let mut g = scenario(Q);
    let walker = play(&mut g, "Nahiri, the Harbinger", None);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
    let card = put(&mut g, Q, "Mountain", Zone::Hand);
    let mut loot = g.clone();
    activate(&mut loot, walker, 0);
    passes(&mut loot);
    let mut decline = loot.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.object_view(card).zone, Zone::Hand);
    assert_eq!(decline.state.players[1].cards_drawn_this_turn, 0);
    branch(&mut loot, Action::Discard { card });
    settle(&mut loot);
    assert_eq!(loot.counter_count(walker, CounterKind::Loyalty), 6);
    assert_eq!(loot.object_view(card).zone, Zone::Graveyard);
    assert_eq!(loot.state.players[1].cards_drawn_this_turn, 1);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut g, Q, "Mind Stone", Zone::Battlefield);
    let enchantment = put(&mut g, P, "Phyrexian Arena", Zone::Battlefield);
    for id in [bear, artifact, enchantment] {
        let mut game = g.clone();
        act(&mut game, ability(walker, 1));
        if id != enchantment {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
            game.state.objects[id as usize].tapped = true;
        }
        target(&mut game, Target::Card(id));
        finish_payment(&mut game);
        if id != enchantment {
            let mut stale = game.clone();
            stale.state.objects[id as usize].tapped = false;
            settle(&mut stale);
            assert!(stale.on_battlefield(id));
        }
        settle(&mut game);
        assert_eq!(game.object_view(id).zone, Zone::Exile);
        assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
    }
}

#[test]
fn nahiri_returns_only_the_same_hasty_artifact_or_creature() {
    for name in ["Mind Stone", "Hill Giant"] {
        let mut g = scenario(P);
        let walker = play(&mut g, "Nahiri, the Harbinger", None);
        settle(&mut g);
        g.add_counter(walker, CounterKind::Loyalty, 4);
        let id = put(&mut g, P, name, Zone::Library);
        let invalid = put(&mut g, P, "Shock", Zone::Library);
        activate(&mut g, walker, 2);
        passes(&mut g);
        assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
        reject(&mut g, Action::ChooseSearch { card: invalid });
        act(&mut g, Action::ChooseSearch { card: id });
        branch(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert!(g.on_battlefield(id) && g.keywords(id).contains(Keywords::HASTE));
        let mut blink = g.clone();
        blink.move_object(id, Zone::Exile);
        blink.move_object(id, Zone::Battlefield);
        assert!(!blink.keywords(id).contains(Keywords::HASTE));
        for game in [&mut g, &mut blink] {
            step(game, Step::End);
            settle(game);
        }
        assert_eq!(g.object_view(id).zone, Zone::Hand);
        assert!(blink.on_battlefield(id));
    }
}

#[test]
fn pack_guardian_flashes_in_and_requires_one_land_for_the_optional_wolf() {
    let mut g = scenario(Q);
    let card = put(&mut g, P, "Forest", Zone::Hand);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    act(&mut g, Action::Pass);
    let guardian = play(&mut g, "Pack Guardian", None);
    passes(&mut g);
    passes(&mut g);
    assert_eq!(stats(&g, guardian), (4, 3));
    reject(&mut g, Action::Discard { card: spell });
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert!(tokens(&decline, WOLF).is_empty());
    assert_eq!(decline.object_view(card).zone, Zone::Hand);
    branch(&mut g, Action::Discard { card });
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(tokens(&g, WOLF).len(), 1);
    assert!(g.state.stack.is_empty());
}

#[test]
fn amalgam_waits_for_a_real_graveyard_entry_or_a_resolved_graveyard_cast() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let observer = soi(&mut g, P, "Prized Amalgam", Zone::Graveyard);
        let giant = put(&mut g, P, "Hill Giant", Zone::Graveyard);
        if active == P {
            g.grant_graveyard_permission(P, g.object_ref(giant), GraveyardCastKind::Cast);
            cast(&mut g, giant, None);
            let mut countered = g.clone();
            let cancel = put(&mut countered, Q, "Cancel", Zone::Hand);
            act(&mut countered, Action::Pass);
            cast(&mut countered, cancel, Some(Target::Spell(giant)));
            settle(&mut countered);
            step(&mut countered, Step::End);
            assert!(countered.state.stack.is_empty());
        } else {
            let command = put(&mut g, Q, "Command the Dreadhorde", Zone::Hand);
            announce(&mut g, command, &[Target::Card(giant)]);
        }
        settle(&mut g);
        assert_eq!(g.object_view(giant).controller, active);
        assert_eq!(g.object_view(observer).zone, Zone::Graveyard);
        let mut stale = g.clone();
        stale.move_object(observer, Zone::Exile);
        stale.move_object(observer, Zone::Graveyard);
        for game in [&mut g, &mut stale] {
            step(game, Step::End);
            settle(game);
        }
        assert!(g.on_battlefield(observer) && g.object_view(observer).tapped);
        assert_eq!(stale.object_view(observer).zone, Zone::Graveyard);
    }
}

#[test]
fn seasons_past_allows_zero_or_distinct_values_then_goes_to_the_bottom() {
    let mut g = scenario(P);
    let ids = ["Forest", "Grizzly Bears", "Bear Cub", "Hill Giant"]
        .map(|n| put(&mut g, P, n, Zone::Graveyard));
    let spell = play(&mut g, "Seasons Past", None);
    passes(&mut g);
    let mut none = g.clone();
    let [land, first, duplicate, giant] = ids.map(|id| Action::SelectGraveyardReturn {
        object: g.object_ref(id),
    });
    branch(&mut g, first);
    reject(&mut g, duplicate);
    act(&mut g, land);
    act(&mut g, giant);
    for game in [&mut g, &mut none] {
        act(game, Action::FinishEffectChoice);
        settle(game);
        assert_eq!(game.state.players[0].library.first(), Some(&spell));
    }
    for id in ids {
        assert_eq!(none.object_view(id).zone, Zone::Graveyard);
        assert_eq!(
            g.object_view(id).zone,
            if id == ids[2] {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
    }
}

#[test]
fn harvest_copies_only_own_token_characteristics_without_investigating() {
    let mut g = scenario(P);
    g.create_tokens(P, WOLF, 1, false);
    g.create_tokens(Q, WOLF, 1, false);
    g.create_tokens(P, CLUE, 1, false);
    let original = tokens(&g, WOLF)[0];
    g.add_counter(original, CounterKind::PlusOne, 2);
    g.state.objects[original as usize].tapped = true;
    play(&mut g, "Second Harvest", None);
    settle(&mut g);
    assert_eq!(tokens(&g, WOLF).len(), 2);
    assert_eq!(tokens(&g, CLUE).len(), 2);
    assert_eq!(g.controlled_token_ids(Q).count(), 1);
    assert!(!g.state.players[0].turn_facts.investigated);
    let fresh = tokens(&g, WOLF)
        .into_iter()
        .find(|&id| id != original)
        .unwrap();
    assert_eq!(stats(&g, fresh), (2, 2));
    assert!(!g.object_view(fresh).tapped);
}

#[test]
fn nahiris_discard_draws_before_the_madness_cast() {
    let mut g = scenario(P);
    let walker = play(&mut g, "Nahiri, the Harbinger", None);
    settle(&mut g);
    let card = put(&mut g, P, "Insatiable Gorgers", Zone::Hand);
    activate(&mut g, walker, 0);
    passes(&mut g);
    act(&mut g, Action::Discard { card });
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    let payment = [0, 0, 0, 1, 0, 3];
    g.state.players[0].mana = payment;
    passes(&mut g);
    let object = g.object_ref(card);
    branch(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(&mut g, Action::PayCosts { payment });
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Madness
    );
    settle(&mut g);
    assert!(g.on_battlefield(card));
}

#[test]
fn sigardas_protection_tracks_the_human_subtype_as_the_permanent_transforms() {
    let mut g = scenario(P);
    soi(&mut g, P, "Sigarda, Heron's Grace", Zone::Battlefield);
    soi(&mut g, P, "Cult of the Waxing Moon", Zone::Battlefield);
    let hunter = soi(&mut g, P, "Solitary Hunter", Zone::Battlefield);
    assert!(g.keywords(hunter).contains(Keywords::HEXPROOF));
    g.finish_cleanup();
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(hunter).name(), "One of the Pack");
    assert!(!g.keywords(hunter).contains(Keywords::HEXPROOF));
    assert_eq!(tokens(&g, WOLF).len(), 1);
    step(&mut g, Step::Main1);
    g.state.players[1].mana = [8; 6];
    for _ in 0..2 {
        let shock = put(&mut g, Q, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(hunter)));
        settle(&mut g);
    }
    g.finish_cleanup();
    g.prepare_triggers();
    settle(&mut g);
    assert!(g.keywords(hunter).contains(Keywords::HEXPROOF));
    assert_eq!(tokens(&g, WOLF).len(), 1);
}
#[test]
fn tracker_mole_and_mysteries_share_one_clue_sacrifice_and_ignore_a_token_death() {
    let mut g = scenario(P);
    let tracker = soi(&mut g, P, "Tireless Tracker", Zone::Battlefield);
    let mole = soi(&mut g, P, "Graf Mole", Zone::Battlefield);
    soi(&mut g, P, "Ulvenwald Mysteries", Zone::Battlefield);
    let card = put(&mut g, P, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card });
    settle(&mut g);
    assert!(g.state.players[0].turn_facts.investigated);
    let clue = tokens(&g, CLUE)[0];
    activate(&mut g, clue, 0);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(g.state.stack.len(), 4);
    settle(&mut g);
    assert_eq!(g.counter_count(tracker, CounterKind::PlusOne), 1);
    assert_eq!(g.state.players[0].life, 23);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(tokens(&g, SOLDIER).len(), 1);
    for (victim, count) in [(tokens(&g, SOLDIER)[0], 0), (mole, 1)] {
        let kill = put(&mut g, P, "Murder", Zone::Hand);
        cast(&mut g, kill, Some(Target::Card(victim)));
        settle(&mut g);
        assert_eq!(tokens(&g, CLUE).len(), count);
    }
}

#[test]
fn skinner_and_swallower_check_delirium_at_opposite_upkeeps_and_again_on_resolution() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let swallower = soi(&mut g, P, "Soul Swallower", Zone::Battlefield);
    assert!(g.keywords(swallower).contains(Keywords::TRAMPLE));
    let skinner = play(&mut g, "Obsessive Skinner", None);
    passes(&mut g);
    target(&mut g, Target::Card(victim));
    settle(&mut g);
    assert_eq!(g.counter_count(victim, CounterKind::PlusOne), 1);
    let fourth = delirium(&mut g);
    for (active, id, amount) in [(P, swallower, 3), (Q, skinner, 1)] {
        let mut game = g.clone();
        game.state.active = active;
        step(&mut game, Step::Upkeep);
        if active == Q {
            target(&mut game, Target::Card(id));
        }
        assert_eq!(game.state.stack.len(), 1);
        let mut stale = game.clone();
        stale.move_object(fourth, Zone::Exile);
        settle(&mut stale);
        assert_eq!(stale.counter_count(id, CounterKind::PlusOne), 0);
        settle(&mut game);
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), amount);
    }
}

#[test]
fn sigarda_exiles_an_owned_land_for_a_protected_human_and_cathar_grants_double_strike() {
    let mut g = scenario(P);
    let angel = soi(&mut g, P, "Sigarda, Heron's Grace", Zone::Battlefield);
    let cathar = soi(&mut g, Q, "Veteran Cathar", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Graveyard);
    let wrong = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    assert!(g.keywords(angel).contains(Keywords::FLYING));
    assert!(!g.keywords(angel).contains(Keywords::HEXPROOF));
    assert!(!g.keywords(cathar).contains(Keywords::HEXPROOF));
    act(&mut g, ability(angel, 0));
    let object = g.object_ref(wrong);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    let object = g.object_ref(land);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    finish_payment(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    settle(&mut g);
    let human = tokens(&g, SOLDIER)[0];
    assert!(g.keywords(human).contains(Keywords::HEXPROOF));
    act(&mut g, Action::Pass);
    let mut test = g.clone();
    let card = put(&mut test, Q, "Shock", Zone::Hand);
    act(&mut test, Action::AnnounceCast { card });
    for target in [Target::Player(P), Target::Card(human)] {
        reject(&mut test, Action::ChooseTarget { target });
    }
    target(&mut test, Target::Card(angel));
    g.move_object(angel, Zone::Exile);
    assert!(!g.keywords(human).contains(Keywords::HEXPROOF));
    let beast = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.players[1].mana = [1, 0, 0, 0, 0, 3];
    act(&mut g, ability(cathar, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(beast),
        },
    );
    target(&mut g, Target::Card(human));
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[1].mana, [0; 6]);
    assert!(g.keywords(human).contains(Keywords::DOUBLE_STRIKE));
    g.finish_cleanup();
    assert!(!g.keywords(human).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn sorin_reveals_instead_of_drawing_pays_x_and_counts_the_highest_life_total() {
    let mut g = scenario(P);
    let walker = play(&mut g, "Sorin, Grim Nemesis", None);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 6);
    let mut reveal = g.clone();
    activate(&mut reveal, walker, 0);
    let top = put(&mut reveal, P, "Hill Giant", Zone::Library);
    settle(&mut reveal);
    assert_eq!(reveal.object_view(top).zone, Zone::Hand);
    assert!(
        reveal
            .observe(Q)
            .known_hand
            .contains(&reveal.object_ref(top))
    );
    assert_eq!(reveal.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(reveal.state.players[1].life, 16);
    assert_eq!(reveal.state.players[1].damage_received_this_turn, 0);
    let mut ultimate = g.clone();
    ultimate.add_counter(walker, CounterKind::Loyalty, 3);
    activate(&mut ultimate, walker, 2);
    ultimate.state.players[1].life = 23;
    settle(&mut ultimate);
    let knights = tokens(&ultimate, Card::from_catalogue_id(18254));
    assert_eq!(knights.len(), 23);
    assert_eq!(stats(&ultimate, knights[0]), (1, 1));
    assert!(ultimate.keywords(knights[0]).contains(Keywords::LIFELINK));
    let target_id = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    act(&mut g, ability(walker, 1));
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 7 });
    for amount in [0, 2, 6] {
        let mut game = g.clone();
        branch(&mut game, Action::ChooseSourceCounterAmount { amount });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        target(&mut game, Target::Card(target_id));
        finish_payment(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[0].life, 20 + i128::from(amount));
        assert_eq!(game.on_battlefield(walker), amount < 6);
        assert_eq!(game.on_battlefield(target_id), amount < 3);
    }
}

#[test]
fn gitrog_allows_exactly_two_lands_and_draws_for_its_own_upkeep_sacrifice() {
    let mut g = scenario(P);
    let frog = soi(&mut g, P, "The Gitrog Monster", Zone::Battlefield);
    assert!(g.keywords(frog).contains(Keywords::DEATHTOUCH));
    let [first, second, third] = [(); 3].map(|_| put(&mut g, P, "Forest", Zone::Hand));
    for card in [first, second] {
        act(&mut g, Action::PlayLand { card });
    }
    reject(&mut g, Action::PlayLand { card: third });
    step(&mut g, Step::Upkeep);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(decline.object_view(frog).zone, Zone::Graveyard);
    assert_eq!(decline.state.players[0].cards_drawn_this_turn, 0);
    let object = g.object_ref(frog);
    reject(&mut g, Action::Sacrifice { object });
    let object = g.object_ref(first);
    branch(&mut g, Action::Sacrifice { object });
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert!(g.on_battlefield(frog));
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn traverse_uses_live_delirium_and_hydra_searches_for_a_tapped_nonbasic() {
    let mut g = scenario(P);
    let fourth = delirium(&mut g);
    let creature = put(&mut g, P, "Hill Giant", Zone::Library);
    let basic = put(&mut g, P, "Forest", Zone::Library);
    let nonbasic = put(&mut g, P, "Evolving Wilds", Zone::Library);
    play(&mut g, "Traverse the Ulvenwald", None);
    let mut stale = g.clone();
    stale.move_object(fourth, Zone::Exile);
    passes(&mut stale);
    for card in [creature, nonbasic] {
        reject(&mut stale, Action::ChooseSearch { card });
    }
    act(&mut stale, Action::ChooseSearch { card: basic });
    act(&mut stale, Action::FinishSearch);
    settle(&mut stale);
    assert_eq!(stale.object_view(basic).zone, Zone::Hand);
    passes(&mut g);
    for card in [creature, nonbasic] {
        let mut game = g.clone();
        act(&mut game, Action::ChooseSearch { card });
        branch(&mut game, Action::FinishSearch);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(game.observe(Q).known_hand.contains(&game.object_ref(card)));
    }

    let mut g = scenario(P);
    put(&mut g, P, "Forest", Zone::Battlefield);
    put(&mut g, Q, "Forest", Zone::Battlefield);
    let land = put(&mut g, P, "Evolving Wilds", Zone::Library);
    let hydra = play(&mut g, "Ulvenwald Hydra", None);
    passes(&mut g);
    assert_eq!(stats(&g, hydra), (1, 1));
    assert!(g.keywords(hydra).contains(Keywords::REACH));
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(land).zone, Zone::Library);
    act(&mut g, Action::ChooseOptional { accept: true });
    act(&mut g, Action::ChooseSearch { card: land });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert!(g.on_battlefield(land) && g.object_view(land).tapped);
    assert_eq!(stats(&g, hydra), (2, 2));
}

#[test]
fn wood_investigates_and_grants_one_color_of_mana_to_the_lands_controller() {
    let mut g = scenario(P);
    let card = put(&mut g, Q, "Forest", Zone::Battlefield);
    let aura = play(&mut g, "Weirding Wood", Some(Target::Card(card)));
    settle(&mut g);
    assert_eq!(tokens(&g, CLUE).len(), 1);
    assert!(g.state.players[0].turn_facts.investigated);
    let grantor = g.object_ref(aura);
    let tap = |production| Action::TapGrantedMana {
        card,
        grantor,
        production,
    };
    reject(&mut g, tap([0, 2, 0, 0, 0, 0]));
    act(&mut g, Action::Pass);
    g.state.players[1].mana = [0; 6];
    reject(&mut g, tap([1, 1, 0, 0, 0, 0]));
    branch(&mut g, tap([0, 2, 0, 0, 0, 0]));
    assert!(g.object_view(card).tapped);
    assert_eq!(g.state.players[1].mana, [0, 2, 0, 0, 0, 0]);
}

#[test]
fn gitrog_draws_once_for_each_mill_batch_and_sacrifices_itself_without_a_land() {
    let mut g = scenario(P);
    let frog = soi(&mut g, P, "The Gitrog Monster", Zone::Battlefield);
    for batch in 1..=2 {
        let triton = put(&mut g, P, "Mire Triton", Zone::Hand);
        cast(&mut g, triton, None);
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, batch);
    }
    assert_eq!(g.state.players[0].library.len(), 2);
    step(&mut g, Step::Upkeep);
    passes(&mut g);
    if g.legal_actions().contains(&Action::DeclineEffectPayment) {
        act(&mut g, Action::DeclineEffectPayment);
    }
    settle(&mut g);
    assert_eq!(g.object_view(frog).zone, Zone::Graveyard);
}
