//! Played scenarios for Magic Origins white and blue cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

#[track_caller]
fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn scry(game: &mut Game, player: Player, count: usize, destination: LibraryDestination) {
    let view = game.observe(player).library_choice.unwrap();
    assert!(!view.surveil);
    assert_eq!(view.remaining.len(), count);
    assert!(game.observe(player.other()).library_choice.is_none());
    for object in view.remaining {
        act(
            game,
            Action::ArrangeLibrary {
                card: object.id,
                destination,
            },
        );
    }
}

#[test]
fn anchor_to_the_aether_returns_a_borrowed_creature_to_its_owner_then_scries() {
    let mut game = scenario(P);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let reference = game.object_ref(creature);
    game.record_control(reference, P, None);
    let looked = put(&mut game, P, "Shock", Zone::Library);
    let spell = put(&mut game, P, "Anchor to the Aether", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    let mut missing = game.clone();
    missing.move_object(creature, Zone::Exile);
    settle(&mut missing);
    assert!(missing.observe(P).library_choice.is_none());
    passes(&mut game);
    assert_eq!(
        game.state.players[Q.index()].library.last(),
        Some(&creature)
    );
    scry(&mut game, P, 1, LibraryDestination::Bottom);
    assert_eq!(game.state.players[P.index()].library.first(), Some(&looked));
}

#[test]
fn calculated_dismissal_scries_even_if_its_tax_is_paid_and_checks_mastery_late() {
    let mut game = scenario(Q);
    put(&mut game, P, "Opt", Zone::Graveyard);
    let second = put(&mut game, P, "Divination", Zone::Graveyard);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    let spell = put(&mut game, P, "Calculated Dismissal", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    cast(&mut game, spell, Some(Target::Spell(shock)));
    let mut below = game.clone();
    below.move_object(second, Zone::Exile);
    passes(&mut below);
    act(&mut below, Action::DeclineResolutionMana);
    settle(&mut below);
    assert_eq!(below.state.players[P.index()].life, STARTING_LIFE);

    passes(&mut game);
    choose(
        &mut game,
        |action| matches!(action, Action::PayResolutionMana { payment } if payment.iter().sum::<u32>() == 3),
    );
    scry(&mut game, P, 2, LibraryDestination::Top);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, STARTING_LIFE - 2);
}

#[test]
fn displacement_wave_uses_exact_x_and_excludes_lands() {
    for value in [0, 2] {
        let mut game = scenario(P);
        let zero = put(&mut game, P, "Ornithopter", Zone::Battlefield);
        let two = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let above = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let land = put(&mut game, Q, "Scene of the Crime", Zone::Battlefield);
        let before = game.object_ref(two);
        game.record_control(before, P, None);
        game.state.objects[two as usize].gained_keywords = Keywords::SHROUD;
        let spell = put(&mut game, P, "Displacement Wave", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(zero).zone, Zone::Hand);
        assert_eq!(game.object_view(two).zone == Zone::Hand, value == 2);
        assert_eq!(game.object_view(two).owner, Q);
        assert!(game.on_battlefield(above) && game.on_battlefield(land));
    }
}

#[test]
fn hydrolash_changes_attacker_power_and_draws_even_with_no_attackers() {
    for attacking in [false, true] {
        let mut game = scenario(Q);
        let bear = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let idle = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, P, "Hydrolash", Zone::Hand);
        if attacking {
            game.state.pending = Pending::Attackers;
            game.state.step = Step::DeclareAttackers;
            act(&mut game, Action::Attack { card: bear });
            act(&mut game, Action::FinishAttackers);
        }
        act(&mut game, Action::Pass);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.object_view(bear).power, if attacking { 0 } else { 2 });
        assert_eq!(game.object_view(bear).toughness, 2);
        assert_eq!(game.object_view(idle).power, 3);
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn into_the_void_may_select_zero_and_returns_each_surviving_target_to_its_owner() {
    let mut game = scenario(P);
    let a = put(&mut game, P, "Ornithopter", Zone::Battlefield);
    let b = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, P, "Into the Void", Zone::Hand);
    let mut empty = game.clone();
    announce(&mut empty, spell, &[]);
    settle(&mut empty);
    assert!(empty.on_battlefield(a) && empty.on_battlefield(b));

    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, target(a));
    reject(&mut game, target(a));
    act(&mut game, target(b));
    pay(&mut game);
    let mut one = game.clone();
    one.move_object(a, Zone::Exile);
    settle(&mut one);
    assert_eq!(one.object_view(b).zone, Zone::Hand);
    assert_eq!(one.object_view(a).zone, Zone::Exile);
    settle(&mut game);
    for (id, owner) in [(a, P), (b, Q)] {
        let view = game.object_view(id);
        assert_eq!((view.zone, view.owner), (Zone::Hand, owner));
    }
}

#[test]
fn swift_reckoning_needs_live_mastery_off_turn_and_a_tapped_creature() {
    let mut game = scenario(Q);
    let bears = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let idle = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, P, "Swift Reckoning", Zone::Hand);
    game.state.objects[bears as usize].tapped = true;
    put(&mut game, P, "Opt", Zone::Graveyard);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: spell });
    put(&mut game, P, "Divination", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(idle));
    act(&mut game, target(bears));
    pay(&mut game);
    let mut untapped = game.clone();
    untapped.state.objects[bears as usize].tapped = false;
    settle(&mut untapped);
    assert!(untapped.on_battlefield(bears));
    settle(&mut game);
    assert_eq!(game.object_view(bears).zone, Zone::Graveyard);
}

#[test]
fn alhammarret_reveals_the_opposing_hand_and_restricts_only_the_named_spell() {
    let mut game = scenario(P);
    let alhammarret = put(&mut game, P, "Alhammarret, High Arbiter", Zone::Hand);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    let opt = put(&mut game, Q, "Opt", Zone::Hand);
    let land = put(&mut game, Q, "Island", Zone::Hand);
    cast(&mut game, alhammarret, None);
    passes(&mut game);
    assert_eq!(game.state.pending, Pending::EntryValue { player: P });
    for viewer in [P, Q] {
        let view = game.observe(viewer);
        for id in [land, shock, opt] {
            assert!(view.known_hand.contains(&game.object_ref(id)));
        }
    }
    let choose_shock = Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(rustmage::CardName::from_name("Shock").unwrap()),
    };
    act(&mut game, choose_shock);
    assert!(game.keywords(alhammarret).contains(Keywords::FLYING));
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: shock });
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: opt })
    );
    game.move_object(alhammarret, Zone::Exile);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: shock })
    );
}

#[test]
fn hallowed_moonlight_draws_and_exiles_token_entries_but_allows_a_creature_spell() {
    let mut game = scenario(Q);
    let moonlight = put(&mut game, P, "Hallowed Moonlight", Zone::Hand);
    let alarm = put(&mut game, Q, "Raise the Alarm", Zone::Hand);
    let bears = put(&mut game, Q, "Grizzly Bears", Zone::Hand);
    cast(&mut game, alarm, None);
    act(&mut game, Action::Pass);
    cast(&mut game, moonlight, None);
    passes(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(
        game.observe(Q)
            .uncast_creature_token_entry_exile
            .unwrap()
            .card,
        moonlight
    );
    settle(&mut game);
    assert!(game.state.objects.iter().enumerate().all(|(id, object)| {
        !game.on_battlefield(id as CardId)
            || object.owner != Q
            || !game.object_view(id as CardId).is_token()
    }));
    cast(&mut game, bears, None);
    settle(&mut game);
    assert!(game.on_battlefield(bears));
}

#[test]
fn mizzium_meddler_can_take_the_exact_target_of_a_spell_cast_in_response() {
    let mut game = scenario(Q);
    let bears = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let meddler = put(&mut game, P, "Mizzium Meddler", Zone::Hand);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(bears)));
    act(&mut game, Action::Pass);
    cast(&mut game, meddler, None);
    passes(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(shock),
        },
    );
    passes(&mut game);
    let choice = game.observe(P).retarget.unwrap();
    assert_eq!(choice.required_target, Some(game.object_ref(meddler)));
    let mut decline = game.clone();
    act(&mut decline, Action::FinishStackTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(bears).zone, Zone::Graveyard);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(meddler),
        },
    );
    settle(&mut game);
    assert!(game.on_battlefield(bears));
    assert!(game.on_battlefield(meddler));
    assert_eq!(game.object_view(meddler).damage, 2);
}

#[test]
fn psychic_rebuttal_copies_the_successfully_countered_spell_only_with_mastery() {
    for mastery in [false, true] {
        let mut game = scenario(Q);
        put(&mut game, P, "Opt", Zone::Graveyard);
        if mastery {
            put(&mut game, P, "Divination", Zone::Graveyard);
        }
        let shock = put(&mut game, Q, "Shock", Zone::Hand);
        let rebuttal = put(&mut game, P, "Psychic Rebuttal", Zone::Hand);
        cast(&mut game, shock, Some(Target::Player(P)));
        act(&mut game, Action::Pass);
        cast(&mut game, rebuttal, Some(Target::Spell(shock)));
        passes(&mut game);
        assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
        if mastery {
            act(&mut game, Action::ChooseOptional { accept: true });
            act(
                &mut game,
                Action::SetStackTarget {
                    index: 0,
                    target: Target::Player(Q),
                },
            );
            act(&mut game, Action::FinishStackTargets);
        }
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].life, STARTING_LIFE);
        assert_eq!(
            game.state.players[Q.index()].life,
            STARTING_LIFE - if mastery { 2 } else { 0 }
        );
    }
}

#[test]
fn sphinxs_tutelage_draws_then_discards_and_mills_until_a_pair_stops_matching() {
    let mut game = scenario(P);
    let tutelage = put(&mut game, P, "Sphinx's Tutelage", Zone::Hand);
    let drawn = put(&mut game, P, "Island", Zone::Library);
    let deepest = put(&mut game, Q, "Shock", Zone::Library);
    let milled = ["Island", "Opt", "Grizzly Bears", "Growth Spiral"]
        .map(|name| put(&mut game, Q, name, Zone::Library));
    cast(&mut game, tutelage, None);
    settle(&mut game);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: tutelage,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    passes(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: drawn });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut game);
    for card in milled {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(deepest).zone, Zone::Library);
}

#[test]
fn talent_of_the_telepath_reveals_seven_and_casts_only_the_mastery_quota() {
    for mastery in [false, true] {
        let mut game = scenario(P);
        put(&mut game, P, "Shock", Zone::Graveyard);
        if mastery {
            put(&mut game, P, "Opt", Zone::Graveyard);
        }
        let deeper = put(&mut game, Q, "Shock", Zone::Library);
        let remainder = ["Island", "Forest", "Hill Giant", "Mountain", "Bear Cub"]
            .map(|name| put(&mut game, Q, name, Zone::Library));
        let second = put(&mut game, Q, "Divination", Zone::Library);
        let first = put(&mut game, Q, "Divination", Zone::Library);
        let talent = put(&mut game, P, "Talent of the Telepath", Zone::Hand);
        cast(&mut game, talent, Some(Target::Player(Q)));
        game.state.players[P.index()].mana = [0; 6];
        passes(&mut game);
        for viewer in [P, Q] {
            let reveal = game.observe(viewer).library_cast_look.unwrap();
            assert!(reveal.public);
            assert_eq!(reveal.cards.len(), 7);
            assert!(reveal.cards.iter().all(|card| card.id != deeper));
        }
        for card in [first, second]
            .into_iter()
            .take(if mastery { 2 } else { 1 })
        {
            let object = game.object_ref(card);
            act(
                &mut game,
                Action::CastRevealedDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
            if matches!(game.state.pending, Pending::PayCosts { .. }) {
                pay(&mut game);
            }
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[P.index()].cards_drawn_this_turn,
            if mastery { 4 } else { 2 }
        );
        for card in remainder.into_iter().chain([first, second]) {
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        assert_eq!(game.object_view(deeper).zone, Zone::Library);
    }
}

#[test]
fn willbreaker_acquires_the_opponent_creature_until_its_source_leaves() {
    let mut game = scenario(P);
    let willbreaker = put(&mut game, P, "Willbreaker", Zone::Hand);
    let bears = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let growth = put(&mut game, P, "Giant Growth", Zone::Hand);
    cast(&mut game, willbreaker, None);
    settle(&mut game);
    cast(&mut game, growth, Some(Target::Card(bears)));
    passes(&mut game);
    assert_eq!(game.object_view(bears).controller, P);
    assert_eq!(game.object_view(bears).power, 2);
    settle(&mut game);
    assert_eq!(game.object_view(bears).power, 5);
    game.move_object(willbreaker, Zone::Exile);
    assert_eq!(game.object_view(bears).controller, Q);
}
