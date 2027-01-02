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
        game.state.objects[two as usize].gained_keywords = Keywords::HEXPROOF;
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
            game.state.step = Step::Attackers;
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
    let valki = put(&mut game, Q, "Valki, God of Lies", Zone::Hand);
    let hagra = put(&mut game, Q, "Hagra Mauling", Zone::Hand);
    let abbey = put(&mut game, Q, "Westvale Abbey", Zone::Hand);
    cast(&mut game, alhammarret, None);
    passes(&mut game);
    assert_eq!(game.state.pending, Pending::EntryValue { player: P });
    for viewer in [P, Q] {
        let view = game.observe(viewer);
        for id in [land, shock, opt, valki, hagra, abbey] {
            assert!(view.known_hand.contains(&game.object_ref(id)));
        }
    }
    let name = |name| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(rustmage::CardName::from_name(name).unwrap()),
    };
    let offered_names: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter(|action| matches!(action, Action::ChooseEntryValue { .. }))
        .collect();
    assert_eq!(
        offered_names,
        ["Shock", "Opt", "Valki, God of Lies", "Hagra Mauling"].map(name)
    );
    for reverse in [
        "Tibalt, Cosmic Impostor",
        "Hagra Broodpit",
        "Ormendahl, Profane Prince",
    ] {
        reject(&mut game, name(reverse));
    }
    act(&mut game, name("Shock"));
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

fn start_attacks(game: &mut Game, attacker: Player, cards: &[CardId]) {
    game.state.active = attacker;
    game.state.priority = attacker;
    game.begin_step(Step::BeginCombat);
    passes(game);
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn consuls_lieutenant_earns_renown_before_buffing_other_declared_attackers() {
    let mut game = scenario(P);
    let lieutenant = put(&mut game, P, "Consul's Lieutenant", Zone::Hand);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let idle = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    cast(&mut game, lieutenant, None);
    settle(&mut game);
    assert!(game.keywords(lieutenant).contains(Keywords::FIRST_STRIKE));
    game.finish_cleanup();
    game.finish_cleanup();
    start_attacks(&mut game, P, &[lieutenant]);
    assert_eq!(game.object_view(attacker).power, 2);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(lieutenant, CounterKind::PlusOne), 1);

    game.finish_cleanup();
    game.finish_cleanup();
    start_attacks(&mut game, P, &[lieutenant, attacker]);
    settle(&mut game);
    assert_eq!(game.object_view(lieutenant).power, 3);
    assert_eq!(game.object_view(attacker).power, 3);
    assert_eq!(game.object_view(idle).power, 2);
}

#[test]
fn enshrouding_mist_prevents_damage_but_untaps_only_the_renowned_target() {
    for renowned in [false, true] {
        let mut game = scenario(Q);
        let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        if renowned {
            game.state.objects[creature as usize]
                .incarnation_history
                .mark_renowned();
        }
        game.state.objects[creature as usize].tapped = true;
        let shock = put(&mut game, Q, "Shock", Zone::Hand);
        let spell = put(&mut game, P, "Enshrouding Mist", Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(creature)));
        act(&mut game, Action::Pass);
        cast(&mut game, spell, Some(Target::Card(creature)));
        settle(&mut game);
        let view = game.object_view(creature);
        assert_eq!((view.power, view.toughness, view.damage), (3, 3, 0));
        assert_eq!(view.tapped, !renowned);
    }
}

#[test]
fn phalanx_and_tactics_grant_distinct_mastery_bonuses_to_the_friendly_cohort() {
    for mastery in [false, true] {
        for phalanx in [false, true] {
            let mut game = scenario(P);
            let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
            let foe = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
            let first = put(&mut game, P, "Opt", Zone::Graveyard);
            let second = put(&mut game, P, "Divination", Zone::Graveyard);
            let spell = put(
                &mut game,
                P,
                if phalanx {
                    "Gideon's Phalanx"
                } else {
                    "Kytheon's Tactics"
                },
                Zone::Hand,
            );
            cast(&mut game, spell, None);
            if !mastery {
                game.move_object(second, Zone::Exile);
            }
            settle(&mut game);
            assert_eq!(game.object_view(first).zone, Zone::Graveyard);
            let bonus = if phalanx {
                Keywords::INDESTRUCTIBLE
            } else {
                Keywords::VIGILANCE
            };
            assert_eq!(game.keywords(ally).contains(bonus), mastery);
            assert!(!game.keywords(foe).contains(bonus));
            assert_eq!(game.object_view(ally).power, if phalanx { 2 } else { 4 });
            assert_eq!(
                game.object_view(ally).toughness,
                if phalanx { 2 } else { 3 }
            );
            if phalanx {
                let knights: Vec<_> = game.controlled_token_ids(P).collect();
                assert_eq!(knights.len(), 4);
                for knight in knights {
                    let view = game.object_view(knight);
                    assert!(view.has_subtype("Knight"));
                    assert_eq!((view.power, view.toughness), (2, 2));
                    assert!(view.keywords.contains(Keywords::VIGILANCE));
                    assert_eq!(view.keywords.contains(bonus), mastery);
                }
            }
        }
    }
}

#[test]
fn jaces_sanctum_discounts_the_generic_cost_and_scries_before_the_spell_draws() {
    let mut game = scenario(P);
    let sanctum = put(&mut game, P, "Jace's Sanctum", Zone::Hand);
    let divination = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, sanctum, None);
    settle(&mut game);
    game.state.players[P.index()].mana = [0, 2, 0, 0, 0, 0];
    cast(&mut game, divination, None);
    passes(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    scry(&mut game, P, 1, LibraryDestination::Top);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn patron_of_the_valiant_adds_only_existing_friendly_plus_one_counters() {
    let mut game = scenario(P);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other_kind = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let patron = put(&mut game, P, "Patron of the Valiant", Zone::Hand);
    game.add_counter(ally, CounterKind::PlusOne, 1);
    game.add_counter(foe, CounterKind::PlusOne, 1);
    game.add_counter(other_kind, CounterKind::Charge, 1);
    cast(&mut game, patron, None);
    settle(&mut game);
    assert!(game.keywords(patron).contains(Keywords::FLYING));
    for (card, count) in [(ally, 2), (foe, 1), (other_kind, 0), (patron, 0)] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), count);
    }
}

#[test]
fn send_to_sleep_taps_surviving_targets_and_only_mastery_skips_untap() {
    for mastery in [false, true] {
        let mut game = scenario(P);
        let a = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let b = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, P, "Send to Sleep", Zone::Hand);
        put(&mut game, P, "Opt", Zone::Graveyard);
        if mastery {
            put(&mut game, P, "Divination", Zone::Graveyard);
        }
        announce(&mut game, spell, &[Target::Card(a), Target::Card(b)]);
        game.move_object(b, Zone::Exile);
        settle(&mut game);
        assert!(game.object_view(a).tapped);
        assert_eq!(game.object_view(b).zone, Zone::Exile);
        game.finish_cleanup();
        assert_eq!(game.object_view(a).tapped, mastery);
        game.finish_cleanup();
        game.finish_cleanup();
        assert!(!game.object_view(a).tapped);
    }
}

#[test]
fn sigil_creates_one_white_flying_angel_on_an_own_enchantment_cast() {
    let mut game = scenario(P);
    let sigil = put(&mut game, P, "Sigil of the Empty Throne", Zone::Hand);
    let anthem = put(&mut game, P, "Glorious Anthem", Zone::Hand);
    let bears = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    for spell in [sigil, bears] {
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.controlled_token_ids(P).count(), 0);
    }
    cast(&mut game, anthem, None);
    passes(&mut game);
    let angels: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(angels.len(), 1);
    let angel = game.object_view(angels[0]);
    assert_eq!((angel.power, angel.toughness), (4, 4));
    assert!(angel.has_subtype("Angel") && angel.keywords.contains(Keywords::FLYING));
    assert!(!angel.keywords.contains(Keywords::VIGILANCE));
    assert_eq!(angel.colors, colors::WHITE);
    settle(&mut game);
}

#[test]
fn soulblade_djinn_grows_its_team_when_the_noncreature_spell_is_cast() {
    let mut game = scenario(P);
    let djinn = put(&mut game, P, "Soulblade Djinn", Zone::Hand);
    let bears = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let divination = put(&mut game, P, "Divination", Zone::Hand);
    let opposing = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    for spell in [djinn, bears] {
        cast(&mut game, spell, None);
        settle(&mut game);
    }
    assert_eq!(game.object_view(djinn).power, 4);
    assert!(game.keywords(djinn).contains(Keywords::FLYING));
    cast(&mut game, divination, None);
    passes(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.object_view(djinn).power, 5);
    assert_eq!(game.object_view(bears).power, 3);
    assert_eq!(game.object_view(opposing).power, 2);
    settle(&mut game);
}

#[test]
fn stratus_walk_draws_and_limits_only_its_enchanted_creatures_blocks() {
    let mut game = scenario(P);
    let bearer = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let nearby = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let flying = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    let ground = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let walk = put(&mut game, P, "Stratus Walk", Zone::Hand);
    cast(&mut game, walk, Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert!(game.keywords(bearer).contains(Keywords::FLYING));
    start_attacks(&mut game, Q, &[flying, ground]);
    passes(&mut game);
    reject(
        &mut game,
        Action::Block {
            attacker: ground,
            blocker: bearer,
        },
    );
    assert!(game.legal_actions().contains(&Action::Block {
        attacker: flying,
        blocker: bearer
    }));
    assert!(game.legal_actions().contains(&Action::Block {
        attacker: ground,
        blocker: nearby
    }));
}

#[test]
fn valor_in_akros_triggers_separately_for_two_simultaneous_friendly_creatures() {
    let mut game = scenario(P);
    let valor = put(&mut game, P, "Valor in Akros", Zone::Hand);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let alarm = put(&mut game, P, "Raise the Alarm", Zone::Hand);
    cast(&mut game, valor, None);
    settle(&mut game);
    cast(&mut game, alarm, None);
    passes(&mut game);
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PutTrigger { .. }))
    {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.object_view(ally).power, 4);
    assert_eq!(game.object_view(foe).power, 2);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    assert!(tokens.iter().all(|&card| game.object_view(card).power == 3));
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn pick_cost(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseAdditionalCost { object });
}

#[test]
fn days_undoing_shuffles_both_hand_and_graveyard_and_ends_only_its_casters_turn() {
    for active in [P, Q] {
        let mut game = scenario(active);
        let spell = put(&mut game, P, "Day's Undoing", Zone::Hand);
        let cards = [
            put(&mut game, P, "Divination", Zone::Hand),
            put(&mut game, Q, "Grizzly Bears", Zone::Hand),
            put(&mut game, P, "Shock", Zone::Graveyard),
            put(&mut game, Q, "Opt", Zone::Graveyard),
        ];
        if active == Q {
            put(&mut game, P, "Leyline of Anticipation", Zone::Battlefield);
            act(&mut game, Action::Pass);
        }
        let turn = game.state.turn;
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.hand_count(P), 7);
        assert_eq!(game.hand_count(Q), 7);
        for card in cards {
            assert!(matches!(
                game.object_view(card).zone,
                Zone::Library | Zone::Hand
            ));
        }
        assert_eq!(
            game.object_view(spell).zone,
            if active == P {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(game.state.turn > turn, active == P);
    }
}

#[test]
fn disciple_of_the_ring_pays_the_same_graveyard_cost_for_each_distinct_mode() {
    for mode in 0..4 {
        let mut game = scenario(P);
        let disciple = put(&mut game, P, "Disciple of the Ring", Zone::Battlefield);
        let paid = put(&mut game, P, "Opt", Zone::Graveyard);
        let invalid = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
        let alien = put(&mut game, Q, "Opt", Zone::Graveyard);
        let bears = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[bears as usize].tapped = mode == 3;
        let spell = put(&mut game, P, "Divination", Zone::Hand);
        if mode == 0 {
            cast(&mut game, spell, None);
        }
        act(&mut game, activation(disciple, 0));
        act(&mut game, Action::ChooseMode { mode });
        match mode {
            0 => act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Spell(spell),
                },
            ),
            1 => {}
            _ => act(&mut game, target(bears)),
        }
        for card in [invalid, alien] {
            let object = game.object_ref(card);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        pick_cost(&mut game, paid);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        if mode == 0 {
            passes(&mut game);
            act(&mut game, Action::DeclineResolutionMana);
        }
        settle(&mut game);
        assert_eq!(game.object_view(paid).zone, Zone::Exile);
        assert_eq!(game.object_view(bears).tapped, mode == 2);
        assert_eq!(
            game.object_view(disciple).power,
            if mode == 1 { 4 } else { 3 }
        );
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn grasp_of_the_hieromancer_gives_its_bearer_a_defending_player_target() {
    let mut game = scenario(P);
    let aura = put(&mut game, P, "Grasp of the Hieromancer", Zone::Hand);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let defender = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let walker = put(&mut game, Q, "Chandra, Awakened Inferno", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 6);
    cast(&mut game, aura, Some(Target::Card(attacker)));
    settle(&mut game);
    assert_eq!(game.object_view(attacker).power, 3);
    assert_eq!(game.object_view(attacker).toughness, 3);
    game.begin_step(Step::BeginCombat);
    passes(&mut game);
    let defender_walker = game.object_ref(walker);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: attacker,
            defender: defender_walker,
        },
    );
    act(&mut game, Action::FinishAttackers);
    reject(&mut game, target(ally));
    act(&mut game, target(defender));
    game.move_object(aura, Zone::Graveyard);
    settle(&mut game);
    assert!(game.object_view(defender).tapped);
    assert_eq!(game.object_view(attacker).power, 2);
}

#[test]
fn knight_of_the_white_orchid_can_find_a_nonbasic_plains_and_rechecks_lands() {
    let mut game = scenario(P);
    let knight = put(&mut game, P, "Knight of the White Orchid", Zone::Hand);
    let land = put(&mut game, Q, "Island", Zone::Battlefield);
    let nonbasic = put(&mut game, P, "Savai Triome", Zone::Library);
    let wrong = put(&mut game, P, "Island", Zone::Library);
    cast(&mut game, knight, None);
    passes(&mut game);
    let mut equal = game.clone();
    equal.move_object(land, Zone::Hand);
    settle(&mut equal);
    assert_eq!(equal.object_view(nonbasic).zone, Zone::Library);

    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: nonbasic });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert!(game.on_battlefield(nonbasic));
    assert!(game.keywords(knight).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn relic_seeker_can_search_after_becoming_renowned_and_can_decline() {
    let mut game = scenario(P);
    let seeker = put(&mut game, P, "Relic Seeker", Zone::Hand);
    let equipment = put(&mut game, P, "Short Bow", Zone::Library);
    cast(&mut game, seeker, None);
    settle(&mut game);
    game.finish_cleanup();
    game.finish_cleanup();
    start_attacks(&mut game, P, &[seeker]);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    passes(&mut game);
    passes(&mut game);
    assert_eq!(game.counter_count(seeker, CounterKind::PlusOne), 1);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(equipment).zone, Zone::Library);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::ChooseSearch { card: equipment });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(equipment).zone, Zone::Hand);
}

#[test]
fn starfield_of_nyx_returns_an_enchantment_and_animates_only_above_threshold() {
    let mut game = scenario(P);
    let starfield = put(&mut game, P, "Starfield of Nyx", Zone::Hand);
    let class = put(&mut game, P, "Paladin Class", Zone::Battlefield);
    put(&mut game, P, "Leyline of Anticipation", Zone::Battlefield);
    let sanctum = put(&mut game, P, "Jace's Sanctum", Zone::Battlefield);
    let arena = put(&mut game, P, "Phyrexian Arena", Zone::Graveyard);
    cast(&mut game, starfield, None);
    settle(&mut game);
    assert!(!game.is_creature(class));
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    act(&mut game, target(arena));
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert!(game.on_battlefield(arena));
    assert!(game.is_creature(class) && game.is_creature(sanctum));
    assert_eq!(game.object_view(class).power, 1);
    assert_eq!(game.object_view(sanctum).power, 4);
    assert!(!game.is_creature(starfield));
    game.move_object(arena, Zone::Graveyard);
    assert!(!game.is_creature(class));
}

#[test]
fn thopter_spy_network_checks_its_upkeep_artifact_and_draws_once_for_simultaneous_hits() {
    let mut game = scenario(P);
    let network = put(&mut game, P, "Thopter Spy Network", Zone::Hand);
    let first = put(&mut game, P, "Gingerbrute", Zone::Battlefield);
    let second = put(&mut game, P, "Gingerbrute", Zone::Battlefield);
    let nonartifact = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, network, None);
    settle(&mut game);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    let token = game.controlled_token_ids(P).next().unwrap();
    let view = game.object_view(token);
    assert!(view.has_subtype("Thopter") && view.keywords.contains(Keywords::FLYING));
    assert_eq!(
        view.kinds & (ARTIFACT_KIND | CREATURE_KIND),
        ARTIFACT_KIND | CREATURE_KIND
    );
    assert_eq!(view.colors, 0);
    start_attacks(&mut game, P, &[first, second, nonartifact]);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn tragic_arrogance_lets_its_caster_keep_an_artifact_land_and_choose_for_both_players() {
    let mut game = scenario(P);
    let artifact_land = put(&mut game, P, "Scene of the Crime", Zone::Battlefield);
    let artifact = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, P, "Tragic Arrogance", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    for card in [artifact_land, ally, second] {
        assert_eq!(game.actor(), Some(P));
        assert!(game.on_battlefield(artifact) && game.on_battlefield(first));
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseEffectObject { object });
    }
    settle(&mut game);
    for card in [artifact_land, ally, second] {
        assert!(game.on_battlefield(card));
    }
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
}

#[test]
fn turn_to_frog_preserves_artifact_type_and_counters_while_replacing_abilities() {
    let mut game = scenario(P);
    let subject = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    game.add_counter(subject, CounterKind::PlusOne, 1);
    let frog = put(&mut game, P, "Turn to Frog", Zone::Hand);
    cast(&mut game, frog, Some(Target::Card(subject)));
    settle(&mut game);
    let view = game.object_view(subject);
    assert_eq!(view.kinds, ARTIFACT_KIND | CREATURE_KIND);
    assert!(view.has_subtype("Frog"));
    assert_eq!(view.colors, colors::BLUE);
    assert_eq!((view.power, view.toughness), (2, 2));
    assert!(!view.keywords.contains(Keywords::FLYING));
    game.finish_cleanup();
    assert!(game.keywords(subject).contains(Keywords::FLYING));
}

#[test]
fn whirler_rogue_can_tap_its_two_new_thopters_to_make_a_creature_unblockable() {
    let mut game = scenario(P);
    let rogue = put(&mut game, P, "Whirler Rogue", Zone::Hand);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, rogue, None);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for &card in &tokens {
        let view = game.object_view(card);
        assert_eq!((view.power, view.toughness), (1, 1));
        assert!(view.has_subtype("Thopter") && view.keywords.contains(Keywords::FLYING));
        assert_eq!(view.kinds, ARTIFACT_KIND | CREATURE_KIND);
        assert_eq!(view.colors, 0);
    }
    act(&mut game, activation(rogue, 0));
    act(&mut game, target(ally));
    for &token in &tokens {
        pick_cost(&mut game, token);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(tokens.iter().all(|&token| game.object_view(token).tapped));
    settle(&mut game);
    assert!(game.keywords(ally).contains(Keywords::CANT_BE_BLOCKED));
}

fn loyalty(game: &mut Game, card: CardId, ability: u16, target_card: Option<CardId>) {
    act(game, activation(card, ability));
    if let Some(card) = target_card {
        act(game, target(card));
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    settle(game);
}

#[test]
fn jace_loots_into_his_exact_back_face_and_uses_each_loyalty_ability() {
    let mut game = scenario(P);
    let jace = put(&mut game, P, "Jace, Vryn's Prodigy", Zone::Hand);
    let discard = put(&mut game, P, "Mountain", Zone::Library);
    let spell = put(&mut game, P, "Shock", Zone::Graveyard);
    for name in ["Opt", "Island", "Forest"] {
        put(&mut game, P, name, Zone::Graveyard);
    }
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let divination = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, jace, None);
    settle(&mut game);
    let front = game.object_ref(jace);
    game.finish_cleanup();
    game.finish_cleanup();
    game.state.players[P.index()].mana = [8; 6];
    act(
        &mut game,
        Action::Activate {
            card: jace,
            ability: 0,
            counter_payment: Counters::default(),
            target: None,
            payment: [0; 6],
        },
    );
    passes(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Hand);
    let mut too_few = game.clone();
    too_few.move_object(spell, Zone::Exile);
    act(&mut too_few, Action::Discard { card: discard });
    settle(&mut too_few);
    assert_eq!(too_few.object_ref(jace), front);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);

    assert_eq!(game.object_view(jace).name, "Jace, Telepath Unbound");
    assert_ne!(game.object_ref(jace), front);
    assert_eq!(game.counter_count(jace, CounterKind::Loyalty), 5);
    game.begin_step(Step::Main1);
    game.state.players[P.index()].mana = [8; 6];
    let mut shrink = game.clone();
    loyalty(&mut shrink, jace, 0, Some(enemy));
    assert_eq!(shrink.object_view(enemy).power, 1);
    assert_eq!(shrink.object_view(enemy).toughness, 3);
    shrink.finish_cleanup();
    assert_eq!(shrink.object_view(enemy).power, 1);
    shrink.finish_cleanup();
    assert_eq!(shrink.object_view(enemy).power, 3);

    let mut grave = game.clone();
    loyalty(&mut grave, jace, 1, Some(spell));
    choose(
        &mut grave,
        |action| matches!(action, Action::AnnounceGraveyardPaid { object, .. } if object.card == spell),
    );
    act(
        &mut grave,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(&mut grave);
    settle(&mut grave);
    assert_eq!(grave.object_view(spell).zone, Zone::Exile);
    assert_eq!(grave.state.players[Q.index()].life, STARTING_LIFE - 2);

    game.add_counter(jace, CounterKind::Loyalty, 4);
    loyalty(&mut game, jace, 2, None);
    let before = game.state.players[Q.index()].library.len();
    cast(&mut game, divination, None);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    passes(&mut game);
    assert_eq!(game.state.players[Q.index()].library.len(), before - 5);
    assert_eq!(game.object_view(divination).zone, Zone::Stack);
    settle(&mut game);
}

#[test]
fn kytheon_transforms_after_three_declarations_and_gideon_uses_each_loyalty_ability() {
    let mut game = scenario(P);
    let kytheon = put(&mut game, P, "Kytheon, Hero of Akros", Zone::Hand);
    let a = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, kytheon, None);
    settle(&mut game);
    act(&mut game, activation(kytheon, 0));
    pay(&mut game);
    settle(&mut game);
    assert!(game.keywords(kytheon).contains(Keywords::INDESTRUCTIBLE));

    let front = game.object_ref(kytheon);
    game.finish_cleanup();
    game.finish_cleanup();
    let mut short = game.clone();
    start_attacks(&mut short, P, &[kytheon, a]);
    short.begin_step(Step::EndCombat);
    short.prepare_triggers();
    settle(&mut short);
    assert_eq!(short.object_ref(kytheon), front);
    start_attacks(&mut game, P, &[kytheon, a, b]);
    game.move_object(b, Zone::Exile);
    game.begin_step(Step::EndCombat);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(kytheon).name, "Gideon, Battle-Forged");
    assert_ne!(game.object_ref(kytheon), front);
    assert_eq!(game.counter_count(kytheon, CounterKind::Loyalty), 3);
    game.begin_step(Step::Main2);

    let mut untap = game.clone();
    assert!(untap.object_view(a).tapped);
    loyalty(&mut untap, kytheon, 1, Some(a));
    assert!(!untap.object_view(a).tapped);
    assert!(untap.keywords(a).contains(Keywords::INDESTRUCTIBLE));
    untap.finish_cleanup();
    assert!(untap.keywords(a).contains(Keywords::INDESTRUCTIBLE));
    untap.finish_cleanup();
    assert!(!untap.keywords(a).contains(Keywords::INDESTRUCTIBLE));

    let mut animation = game.clone();
    animation.change_object_form(
        animation.object_ref(kytheon),
        AnimationSpec {
            creature_types: AnimationCreatureTypes::Named(&["Frog"]),
            base: Some((1, 1)),
            ..AnimationSpec::UNTIL_END_OF_TURN
        },
        AnimationTypeMode::AddCreature,
    );
    loyalty(&mut animation, kytheon, 2, None);
    let view = animation.object_view(kytheon);
    assert_eq!(
        view.kinds & (PLANESWALKER_KIND | CREATURE_KIND),
        PLANESWALKER_KIND | CREATURE_KIND
    );
    assert_eq!((view.power, view.toughness), (4, 4));
    for subtype in ["Frog", "Human", "Soldier"] {
        assert!(view.has_subtype(subtype));
    }
    assert!(view.keywords.contains(Keywords::INDESTRUCTIBLE));
    animation.state.players[P.index()].mana = [8; 6];
    cast(&mut animation, shock, Some(Target::Card(kytheon)));
    settle(&mut animation);
    assert_eq!(animation.object_view(kytheon).damage, 0);
    assert_eq!(animation.counter_count(kytheon, CounterKind::Loyalty), 3);

    loyalty(&mut game, kytheon, 0, Some(rival));
    game.finish_cleanup();
    game.begin_step(Step::BeginCombat);
    passes(&mut game);
    reject(&mut game, Action::Attack { card: rival });
    let defender = game.object_ref(kytheon);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: rival,
            defender,
        },
    );
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn hixus_exiles_the_actual_combat_damage_source_and_returns_it_to_its_owner() {
    let mut game = scenario(Q);
    let hixus = put(&mut game, P, "Hixus, Prison Warden", Zone::Hand);
    let attacker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    start_attacks(&mut game, Q, &[attacker]);
    act(&mut game, Action::Pass);
    game.state.players[P.index()].mana = [8; 6];
    cast(&mut game, hixus, None);
    settle(&mut game);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, STARTING_LIFE - 2);
    assert_eq!(game.object_view(attacker).zone, Zone::Exile);
    game.move_object(hixus, Zone::Exile);
    assert!(game.on_battlefield(attacker));
    assert_eq!(game.object_view(attacker).controller, Q);
}
