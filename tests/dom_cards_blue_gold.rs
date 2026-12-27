//! Actual Dominaria blue spell, entry, combat, and Aura outcomes.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const O: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn reach(game: &mut Game, mut ready: impl FnMut(&Game) -> bool) {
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

fn target(game: &mut Game, value: Target) {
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
