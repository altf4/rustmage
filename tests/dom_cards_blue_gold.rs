//! Actual Dominaria blue spell, entry, combat, and Aura outcomes.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const O: Player = Player::P1;

pub(super) fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

pub(super) fn reach(game: &mut Game, mut ready: impl FnMut(&Game) -> bool) {
    for _ in 0..32 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("priority and trigger ordering did not reach the expected decision");
}

pub(super) fn target(game: &mut Game, value: Target) {
    let action = Action::ChooseTarget { target: value };
    reach(game, |game| game.legal_actions().contains(&action));
    act(game, action);
}

fn spell_on_stack(game: &Game) -> Target {
    Target::Spell(game.state.stack.last().unwrap().source.unwrap().id)
}

fn kick(game: &mut Game, card: CardId, kicked: bool, selected: Option<Target>) {
    act(game, Action::AnnounceCast { card });
    for _ in 0..4 {
        match game.state.pending {
            Pending::Kicker { .. } => act(game, Action::ChooseKicker { pay: kicked }),
            Pending::Targets { .. } => act(
                game,
                Action::ChooseTarget {
                    target: selected.unwrap(),
                },
            ),
            Pending::PayCosts { .. } => {
                pay(game);
                return;
            }
            _ => panic!("unexpected kicker continuation: {:?}", game.state.pending),
        }
    }
    panic!("kicker cast did not finish");
}

#[test]
fn kicked_drake_and_blink_follow_the_paid_receipt() {
    for kicked in [false, true] {
        let mut game = scenario(P);
        let drake = put(&mut game, P, "Academy Drake", Zone::Hand);
        kick(&mut game, drake, kicked, None);
        settle(&mut game);
        assert_eq!(
            game.counter_count(drake, CounterKind::PlusOne),
            if kicked { 2 } else { 0 }
        );
        assert!(game.keywords(drake).contains(Keywords::FLYING));
        let creature = spawn(&mut game, O, Card::HillGiant, Zone::Battlefield);
        let blink = put(&mut game, P, "Blink of an Eye", Zone::Hand);
        let before = game.state.players[P.index()].cards_drawn_this_turn;
        kick(&mut game, blink, kicked, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Hand);
        assert_eq!(
            game.state.players[P.index()].cards_drawn_this_turn,
            before + u64::from(kicked)
        );
    }
}

#[test]
fn wizard_only_discounts_journeymage_and_retort() {
    let mut game = scenario(P);
    let mage = put(&mut game, P, "Academy Journeymage", Zone::Hand);
    let opponent = put(&mut game, O, "Tolarian Scholar", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 4, 0, 0, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: mage });
    let friendly = put(&mut game, P, "Tolarian Scholar", Zone::Battlefield);
    cast(&mut game, mage, None);
    target(&mut game, Target::Card(opponent));
    settle(&mut game);
    assert_eq!(game.object_view(opponent).zone, Zone::Hand);
    assert_eq!(stats(&game, mage), (3, 2));
    let retort = put(&mut game, P, "Wizard's Retort", Zone::Hand);
    let shock = spawn(&mut game, O, Card::Shock, Zone::Hand);
    game.state.players[P.index()].mana = [0, 2, 0, 0, 0, 0];
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Player(P)));
    if game.actor() == Some(O) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, retort, Some(Target::Spell(shock)));
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.object_view(friendly).zone, Zone::Battlefield);
}

#[test]
fn adeliz_buffs_only_current_friendly_wizards_on_spell_cast() {
    let mut game = scenario(P);
    let adeliz = put(&mut game, P, "Adeliz, the Cinder Wind", Zone::Hand);
    cast(&mut game, adeliz, None);
    settle(&mut game);
    assert!(
        game.keywords(adeliz)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    let wizard = put(&mut game, P, "Tolarian Scholar", Zone::Battlefield);
    let opposing = put(&mut game, O, "Tolarian Scholar", Zone::Battlefield);
    let bear = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let draw = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, draw, None);
    settle(&mut game);
    assert_eq!(stats(&game, adeliz), (3, 3));
    assert_eq!(stats(&game, wizard), (3, 4));
    assert_eq!(stats(&game, opposing), (2, 3));
    assert_eq!(stats(&game, bear), (2, 2));
}

#[test]
fn adeliz_captures_a_kindred_wizard_before_it_becomes_a_creature() {
    let mut game = scenario(P);
    let adeliz = put(&mut game, P, "Adeliz, the Cinder Wind", Zone::Battlefield);
    let core = put(&mut game, P, "Firdoch Core", Zone::Battlefield);
    let opt = put(&mut game, P, "Opt", Zone::Hand);
    let glyph = put(&mut game, P, "Zoetic Glyph", Zone::Hand);
    assert!(!game.is_creature(core));
    assert!(game.object_view(core).has_subtype("Wizard"));
    cast(&mut game, opt, None);
    reach(&mut game, |g| g.observe(P).library_choice.is_some());
    let top = game.observe(P).library_choice.unwrap().remaining[0].id;
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut game);
    assert_eq!(stats(&game, adeliz), (3, 3));
    assert!(!game.is_creature(core));
    cast(&mut game, glyph, Some(Target::Card(core)));
    settle(&mut game);
    assert!(game.is_creature(core));
    assert_eq!(stats(&game, core), (6, 5));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(stats(&game, core), (5, 4));
    assert_eq!(stats(&game, adeliz), (2, 2));
}

#[test]
fn blue_auras_use_the_current_exact_host_and_restore_it_on_departure() {
    let mut game = scenario(P);
    let host = put(&mut game, O, "Goblin Piker", Zone::Battlefield);
    let arcane = put(&mut game, P, "Arcane Flight", Zone::Hand);
    cast(&mut game, arcane, Some(Target::Card(host)));
    settle(&mut game);
    assert_eq!(stats(&game, host), (3, 2));
    assert!(game.keywords(host).contains(Keywords::FLYING));
    let freeze = put(&mut game, P, "Deep Freeze", Zone::Hand);
    cast(&mut game, freeze, Some(Target::Card(host)));
    settle(&mut game);
    let saved = game.object_view(host);
    assert_eq!(stats(&game, host), (1, 5));
    assert!(saved.has_subtype("Wall") && saved.has_subtype("Goblin"));
    assert_eq!(
        saved.colors,
        (1 << ChoiceColor::Blue.index()) | (1 << ChoiceColor::Red.index())
    );
    assert!(game.keywords(host).contains(Keywords::DEFENDER));
    assert!(!game.keywords(host).contains(Keywords::FLYING));
    game.move_object(freeze, Zone::Graveyard);
    assert_eq!(stats(&game, host), (3, 2));
    assert!(game.keywords(host).contains(Keywords::FLYING));
}

#[test]
fn arvad_buffs_other_friendly_legends_including_newly_legendary_hosts() {
    let mut game = scenario(P);
    let arvad = put(&mut game, P, "Arvad the Cursed", Zone::Hand);
    cast(&mut game, arvad, None);
    settle(&mut game);
    let other_legend = put(&mut game, O, "Adeliz, the Cinder Wind", Zone::Battlefield);
    let stolen = spawn(&mut game, O, Card::HillGiant, Zone::Battlefield);
    let clutches = put(&mut game, P, "In Bolas's Clutches", Zone::Hand);
    assert_eq!(stats(&game, other_legend), (2, 2));
    cast(&mut game, clutches, Some(Target::Card(stolen)));
    settle(&mut game);
    assert_eq!(game.object_view(stolen).controller, P);
    assert!(
        game.object_view(stolen)
            .effective_legendary
            .unwrap_or(false)
    );
    assert_eq!(stats(&game, stolen), (5, 5));
    assert_eq!(stats(&game, arvad), (3, 3));
    assert!(
        game.keywords(arvad)
            .contains(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    );
    game.move_object(clutches, Zone::Graveyard);
    assert_eq!(stats(&game, stolen), (3, 3));
    assert_eq!(game.object_view(stolen).controller, O);
}

#[test]
fn ordinary_creature_entry_resolves_mill_scry_and_intrinsic_hexproof() {
    let mut game = scenario(P);
    let explorer = put(&mut game, P, "Homarid Explorer", Zone::Hand);
    cast(&mut game, explorer, None);
    target(&mut game, Target::Player(O));
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].library.len(), 4);
    assert_eq!(stats(&game, explorer), (3, 3));
    let sphinx = put(&mut game, P, "Cloudreader Sphinx", Zone::Hand);
    cast(&mut game, sphinx, None);
    reach(&mut game, |g| g.observe(P).library_choice.is_some());
    let look = game.observe(P).library_choice.unwrap();
    assert_eq!(look.remaining.len(), 2);
    assert!(game.observe(O).library_choice.is_none());
    for (index, object) in look.remaining.iter().enumerate() {
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: object.id,
                destination: if index == 0 {
                    LibraryDestination::Bottom
                } else {
                    LibraryDestination::Top
                },
            },
        );
    }
    assert_eq!(
        game.state.players[P.index()].library.first().copied(),
        Some(look.remaining[0].id)
    );
    assert!(game.keywords(sphinx).contains(Keywords::FLYING));
    let snapper = put(&mut game, P, "Cold-Water Snapper", Zone::Hand);
    cast(&mut game, snapper, None);
    settle(&mut game);
    assert_eq!(stats(&game, snapper), (4, 5));
    assert!(game.keywords(snapper).contains(Keywords::HEXPROOF));
}

#[test]
fn trickster_can_tap_and_blank_the_opponents_creature_off_turn() {
    let mut game = scenario(O);
    let master = put(&mut game, O, "Adeliz, the Cinder Wind", Zone::Battlefield);
    let trickster = put(&mut game, P, "Merfolk Trickster", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, trickster, None);
    target(&mut game, Target::Card(master));
    settle(&mut game);
    assert!(game.object_view(master).tapped);
    assert!(
        !game
            .keywords(master)
            .intersects(Keywords::FLYING.union(Keywords::HASTE))
    );
    assert_eq!(stats(&game, trickster), (2, 2));
}

#[test]
fn bounce_spells_and_weight_of_memory_apply_results_in_order() {
    let mut game = scenario(P);
    let land = spawn(&mut game, P, Card::Island, Zone::Battlefield);
    let rescue = put(&mut game, P, "Rescue", Zone::Hand);
    cast(&mut game, rescue, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    let artifact = put(&mut game, P, "Steel Overseer", Zone::Battlefield);
    let bounce = put(&mut game, P, "Temporal Machinations", Zone::Hand);
    let drawn = game.state.players[P.index()].cards_drawn_this_turn;
    cast(&mut game, bounce, Some(Target::Card(artifact)));
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, drawn);
    let top: Vec<_> = game.state.players[P.index()]
        .library
        .iter()
        .rev()
        .copied()
        .take(6)
        .collect();
    let weight = put(&mut game, P, "Weight of Memory", Zone::Hand);
    cast(&mut game, weight, Some(Target::Player(P)));
    settle(&mut game);
    for &card in &top[..3] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    for &card in &top[3..] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn unwind_accepts_a_noncreature_spell_and_untaps_lands_across_seats() {
    let mut game = scenario(O);
    let own = spawn(&mut game, P, Card::Island, Zone::Battlefield);
    let foreign = spawn(&mut game, O, Card::Mountain, Zone::Battlefield);
    game.state.objects[own as usize].tapped = true;
    game.state.objects[foreign as usize].tapped = true;
    let spell = put(&mut game, O, "Divination", Zone::Hand);
    let unwind = put(&mut game, P, "Unwind", Zone::Hand);
    cast(&mut game, spell, None);
    if game.actor() == Some(O) {
        act(&mut game, Action::Pass);
    }
    let wanted = spell_on_stack(&game);
    cast(&mut game, unwind, Some(wanted));
    passes(&mut game);
    for land in [own, foreign] {
        choose(
            &mut game,
            |action| matches!(action, Action::SelectLand { object } | Action::ChooseEffectObject { object } if object.card == land),
        );
    }
    choose(&mut game, |action| {
        matches!(
            action,
            Action::FinishLandSelection | Action::FinishEffectChoice
        )
    });
    assert!(!game.object_view(own).tapped && !game.object_view(foreign).tapped);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.state.players[O.index()].cards_drawn_this_turn, 0);
}

pub(super) fn announce_ability(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

pub(super) fn take_cost(game: &mut Game, card: CardId) {
    let chosen = Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    };
    for _ in 0..8 {
        if game.legal_actions().contains(&chosen) {
            act(game, chosen);
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::ChooseCastCost { .. } | Action::BeginOrderedCosts | Action::PayCosts { .. }
            )
        });
    }
    panic!("the exact cost object was never offered");
}

#[test]
fn historic_cast_drives_the_printed_observers_and_live_timing() {
    let mut game = scenario(O);
    let raff = put(&mut game, P, "Raff Capashen, Ship's Mage", Zone::Hand);
    let assistant = put(&mut game, P, "Artificer's Assistant", Zone::Battlefield);
    put(&mut game, P, "Diligent Excavator", Zone::Battlefield);
    put(
        &mut game,
        P,
        "Jhoira, Weatherlight Captain",
        Zone::Battlefield,
    );
    let runner = put(&mut game, P, "Relic Runner", Zone::Battlefield);
    let blocker = spawn(&mut game, O, Card::GrizzlyBears, Zone::Battlefield);
    act(&mut game, Action::Pass);
    cast(&mut game, raff, None);
    // Raff itself is historic. Resolve its cast triggers before testing the live grant.
    target(&mut game, Target::Player(O));
    reach(&mut game, |g| g.observe(P).library_choice.is_some());
    let look = game.observe(P).library_choice.unwrap();
    assert_eq!(look.remaining.len(), 1);
    assert!(game.observe(O).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: look.remaining[0].id,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[O.index()].library.len(), 6);
    assert!(game.keywords(assistant).contains(Keywords::FLYING));
    assert!(game.keywords(raff).contains(Keywords::FLYING));
    assert!(!game.can_block_pair(blocker, runner));
    let artifact = put(&mut game, P, "Candy Trail", Zone::Hand);
    let vanilla = spawn(&mut game, P, Card::GrizzlyBears, Zone::Hand);
    if game.actor() == Some(O) {
        act(&mut game, Action::Pass);
    }
    assert!(game.legal_actions().iter().any(|action| matches!(action,
        Action::Cast { card, .. } | Action::AnnounceCast { card } if *card == artifact)));
    reject(&mut game, Action::AnnounceCast { card: vanilla });
    game.move_object(raff, Zone::Graveyard);
    reject(&mut game, Action::AnnounceCast { card: artifact });
}

#[test]
fn aryel_creates_a_knight_and_pays_a_distinct_group_to_destroy() {
    let mut game = scenario(P);
    let aryel = put(
        &mut game,
        P,
        "Aryel, Knight of Windgrace",
        Zone::Battlefield,
    );
    announce_ability(&mut game, aryel, 0);
    pay(&mut game);
    settle(&mut game);
    let knight = game
        .observe(P)
        .objects
        .into_iter()
        .find(|row| row.is_token() && row.has_subtype("Knight"))
        .unwrap();
    assert!(game.keywords(knight.id).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&game, knight.id), (2, 2));
    assert!(game.object_view(aryel).tapped);
    game.state.objects[aryel as usize].tapped = false;
    let victim = put(&mut game, O, "Llanowar Elves", Zone::Battlefield);
    announce_ability(&mut game, aryel, 1);
    reject(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, Action::ChooseX { value: 1 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    take_cost(&mut game, knight.id);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(aryel).tapped && game.object_view(knight.id).tapped);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn ward_tracks_the_historic_characteristic_at_departure() {
    for (name, expected) in [("Steel Overseer", 2), ("Grizzly Bears", 0)] {
        let mut game = scenario(P);
        let host = put(&mut game, P, name, Zone::Battlefield);
        let ward = put(&mut game, P, "Curator's Ward", Zone::Hand);
        cast(&mut game, ward, Some(Target::Card(host)));
        settle(&mut game);
        assert!(game.keywords(host).contains(Keywords::HEXPROOF));
        let sweep = put(&mut game, P, "Day of Judgment", Zone::Hand);
        cast(&mut game, sweep, None);
        settle(&mut game);
        assert_eq!(game.object_view(host).zone, Zone::Graveyard);
        assert_eq!(
            game.state.players[P.index()].cards_drawn_this_turn,
            expected
        );
    }
}

#[test]
fn darigaaz_keeps_three_exact_egg_counters_and_returns_on_its_owners_upkeep() {
    let mut game = scenario(O);
    let dragon = put(&mut game, P, "Darigaaz Reincarnated", Zone::Battlefield);
    assert!(
        game.keywords(dragon).contains(
            Keywords::FLYING
                .union(Keywords::HASTE)
                .union(Keywords::TRAMPLE)
        )
    );
    game.state.objects[dragon as usize].controller = O;
    let murder = put(&mut game, O, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(dragon)));
    settle(&mut game);
    assert_eq!(game.object_view(dragon).zone, Zone::Exile);
    assert_eq!(game.counter_count(dragon, CounterKind::Egg), 3);
    game.begin_step(Step::Upkeep);
    assert!(game.state.pending_triggers.is_empty());
    game.state.active = P;
    for remaining in [2, 1, 0] {
        game.begin_step(Step::Upkeep);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.counter_count(dragon, CounterKind::Egg), remaining);
    }
    assert_eq!(game.object_view(dragon).zone, Zone::Battlefield);
    assert_eq!(game.object_view(dragon).controller, P);
}

#[test]
fn firesong_uses_red_stack_lifelink_and_separate_white_life_events() {
    let mut game = scenario(P);
    put(&mut game, P, "Firesong and Sunspeaker", Zone::Battlefield);
    let helix = put(&mut game, P, "Lightning Helix", Zone::Hand);
    cast(&mut game, helix, Some(Target::Player(O)));
    for _ in 0..2 {
        target(&mut game, Target::Player(O));
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 26);
    assert_eq!(game.state.players[O.index()].life, 11);
}

#[test]
fn garna_recovers_only_this_turn_and_slimefoot_trades_its_exact_token() {
    let mut game = scenario(P);
    let old = spawn(&mut game, P, Card::GrizzlyBears, Zone::Graveyard);
    let recent = spawn(&mut game, P, Card::HillGiant, Zone::Hand);
    game.move_object(recent, Zone::Graveyard);
    let slimefoot = put(&mut game, P, "Slimefoot, the Stowaway", Zone::Battlefield);
    announce_ability(&mut game, slimefoot, 0);
    pay(&mut game);
    settle(&mut game);
    let token = game
        .observe(P)
        .objects
        .into_iter()
        .find(|row| row.is_token() && row.has_subtype("Saproling"))
        .unwrap();
    let shock = spawn(&mut game, P, Card::Shock, Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(token.id)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
    assert_eq!(game.state.players[O.index()].life, 19);
    let garna = put(&mut game, P, "Garna, the Bloodflame", Zone::Hand);
    cast(&mut game, garna, None);
    settle(&mut game);
    assert_eq!(game.object_view(recent).zone, Zone::Hand);
    assert_eq!(game.object_view(old).zone, Zone::Graveyard);
    assert!(game.keywords(slimefoot).contains(Keywords::HASTE));
    assert!(!game.keywords(garna).contains(Keywords::HASTE));
}

#[test]
fn radha_retains_only_the_mana_from_the_actual_declared_attackers() {
    let mut game = scenario(P);
    let radha = put(&mut game, P, "Grand Warlord Radha", Zone::Battlefield);
    let bear = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    assert!(game.keywords(radha).contains(Keywords::HASTE));
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: radha });
    act(&mut game, Action::Attack { card: bear });
    act(&mut game, Action::FinishAttackers);
    let split = Action::ChooseMana {
        production: [0, 0, 0, 1, 1, 0],
    };
    reach(&mut game, |g| g.legal_actions().contains(&split));
    act(&mut game, split);
    game.clear_step_mana(false, true);
    assert_eq!(game.state.players[P.index()].mana, [0, 0, 0, 1, 1, 0]);
    game.clear_step_mana(false, false);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn kicked_slinn_bounces_only_nonexempt_creatures_and_hallar_counts_once() {
    let mut game = scenario(P);
    let hallar = put(&mut game, P, "Hallar, the Firefletcher", Zone::Battlefield);
    let ordinary = spawn(&mut game, O, Card::GrizzlyBears, Zone::Battlefield);
    let merfolk = put(&mut game, O, "Merfolk Trickster", Zone::Battlefield);
    let slinn = put(&mut game, P, "Slinn Voda, the Rising Deep", Zone::Hand);
    game.state.players[P.index()].mana = [0, 9, 0, 0, 0, 9];
    kick(&mut game, slinn, true, None);
    // The damage uses the count at departure, even when the first instruction
    // can no longer add a counter to the original source.
    let mut bounced = game.clone();
    reach(&mut bounced, |g| {
        g.state.stack.len() == 2 && g.state.pending == Pending::Priority
    });
    bounced.add_counter(hallar, CounterKind::PlusOne, 2);
    bounced.add_counter(hallar, CounterKind::Stun, 1);
    let unsummon = put(&mut bounced, P, "Unsummon", Zone::Hand);
    bounced.state.players[P.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut bounced, unsummon, Some(Target::Card(hallar)));
    settle(&mut bounced);
    assert_eq!(bounced.object_view(hallar).zone, Zone::Hand);
    assert_eq!(bounced.state.players[O.index()].life, 18);

    settle(&mut game);
    assert_eq!(game.state.players[O.index()].life, 19);
    assert_eq!(game.object_view(hallar).zone, Zone::Hand);
    assert_eq!(game.object_view(ordinary).zone, Zone::Hand);
    assert_eq!(game.object_view(merfolk).zone, Zone::Battlefield);
    assert_eq!(game.object_view(slinn).zone, Zone::Battlefield);
}

#[test]
fn legendary_sorceries_require_a_witness_and_keep_separate_results() {
    let mut game = scenario(P);
    let karn = put(&mut game, P, "Karn's Temporal Sundering", Zone::Hand);
    let rebirth = put(&mut game, P, "Primevals' Glorious Rebirth", Zone::Hand);
    let ordinary = spawn(&mut game, O, Card::HillGiant, Zone::Battlefield);
    let legend = put(&mut game, P, "Adeliz, the Cinder Wind", Zone::Graveyard);
    let land = put(&mut game, P, "Boseiju, Who Endures", Zone::Graveyard);
    let exclusion = spawn(&mut game, P, Card::GrizzlyBears, Zone::Graveyard);
    reject(&mut game, Action::AnnounceCast { card: karn });
    reject(&mut game, Action::AnnounceCast { card: rebirth });
    put(&mut game, P, "Naban, Dean of Iteration", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: karn });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(O),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ordinary),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(karn).zone, Zone::Exile);
    assert_eq!(game.object_view(ordinary).zone, Zone::Hand);
    assert_eq!(
        game.observe(P)
            .turn_schedule
            .unwrap()
            .pending
            .last()
            .unwrap()
            .player,
        O
    );
    cast(&mut game, rebirth, None);
    settle(&mut game);
    assert_eq!(game.object_view(legend).zone, Zone::Battlefield);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(exclusion).zone, Zone::Graveyard);
}

#[test]
fn naban_uses_the_exact_wizard_entrant_and_actual_trigger_controller() {
    let mut game = scenario(P);
    put(&mut game, P, "Naban, Dean of Iteration", Zone::Battlefield);
    let mage = put(&mut game, P, "Academy Journeymage", Zone::Hand);
    let first = spawn(&mut game, O, Card::GrizzlyBears, Zone::Battlefield);
    let second = spawn(&mut game, O, Card::HillGiant, Zone::Battlefield);
    cast(&mut game, mage, None);
    target(&mut game, Target::Card(first));
    target(&mut game, Target::Card(second));
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
}

#[test]
fn sage_requires_a_separate_controlled_artifact_to_draw() {
    let mut game = scenario(P);
    let sage = put(&mut game, P, "Sage of Lat-Nam", Zone::Battlefield);
    put(&mut game, O, "Candy Trail", Zone::Battlefield);
    let use_sage = Action::AnnounceActivate {
        card: sage,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, use_sage.clone());
    let own = put(&mut game, P, "Candy Trail", Zone::Battlefield);
    act(&mut game, use_sage);
    take_cost(&mut game, own);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(sage).tapped);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn shanna_scales_and_allows_opposing_spells_but_not_abilities() {
    let mut game = scenario(O);
    let shanna = put(&mut game, P, "Shanna, Sisay's Legacy", Zone::Battlefield);
    let ally = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    assert_eq!(stats(&game, shanna), (2, 2));
    let trickster = put(&mut game, O, "Merfolk Trickster", Zone::Hand);
    cast(&mut game, trickster, None);
    let legal = Action::ChooseTarget {
        target: Target::Card(ally),
    };
    reach(&mut game, |g| g.legal_actions().contains(&legal));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(shanna),
        },
    );
    act(&mut game, legal);
    settle(&mut game);
    assert!(game.object_view(ally).tapped);
    let shock = spawn(&mut game, O, Card::Shock, Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(shanna)));
    settle(&mut game);
    assert_eq!(game.object_view(shanna).zone, Zone::Graveyard);
}

#[test]
fn canonical_befuddle_tempest_djinn_and_tetsuko_use_live_characteristics() {
    let mut game = scenario(P);
    let blocker = spawn(&mut game, O, Card::HillGiant, Zone::Battlefield);
    let larger = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let narrow = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let tetsuko = put(&mut game, P, "Tetsuko Umezawa, Fugitive", Zone::Hand);
    let djinn = put(&mut game, P, "Tempest Djinn", Zone::Hand);
    spawn(&mut game, P, Card::Island, Zone::Battlefield);
    spawn(&mut game, O, Card::Island, Zone::Battlefield);
    put(&mut game, P, "Watery Grave", Zone::Battlefield);
    for card in [tetsuko, djinn] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    assert_eq!(stats(&game, djinn), (1, 4));
    assert!(game.keywords(djinn).contains(Keywords::FLYING));
    assert!(game.can_block_pair(blocker, larger));
    assert!(!game.can_block_pair(blocker, narrow));
    let befuddle = put(&mut game, P, "Befuddle", Zone::Hand);
    cast(&mut game, befuddle, Some(Target::Card(larger)));
    settle(&mut game);
    assert_eq!(stats(&game, larger), (-2, 2));
    assert!(!game.can_block_pair(blocker, larger));
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn canonical_landfall_and_card_draw_spells_keep_separate_outcomes() {
    let mut game = scenario(P);
    let tatyova = put(&mut game, P, "Tatyova, Benthic Druid", Zone::Hand);
    let land = spawn(&mut game, P, Card::Island, Zone::Hand);
    let opt = put(&mut game, P, "Opt", Zone::Hand);
    let divination = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, tatyova, None);
    settle(&mut game);
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    let second = put(&mut game, P, "Island", Zone::Library);
    let top = put(&mut game, P, "Forest", Zone::Library);
    cast(&mut game, opt, None);
    reach(&mut game, |g| g.observe(P).library_choice.is_some());
    assert!(game.observe(O).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    cast(&mut game, divination, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 4);
    assert_eq!(game.object_view(top).zone, Zone::Library);
}
