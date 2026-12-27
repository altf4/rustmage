//! Actual Dominaria delayed, linked, alternative and chapter rules.
use super::dom_cards_blue_gold::{announce_ability, reach, take_cost, target};
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const O: Player = Player::P1;

fn step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

fn optional(game: &mut Game, accept: bool) {
    let action = Action::ChooseOptional { accept };
    reach(game, |g| g.legal_actions().contains(&action));
    act(game, action);
}

fn finish_optional_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn loyalty(game: &mut Game, actor: CardId, slot: u16, selected: Option<Target>) {
    choose(game, |action| match action {
        Action::AnnounceActivate { card, ability, .. } => *card == actor && *ability == slot,
        Action::Activate {
            card,
            ability,
            target,
            ..
        } => *card == actor && *ability == slot && *target == selected,
        _ => false,
    });
    if let Some(selected) = selected
        && matches!(game.state.pending, Pending::Targets { .. })
    {
        act(game, Action::ChooseTarget { target: selected });
    }
    finish_optional_targets(game);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn alternate_prices_offer_their_exact_payment_and_preserve_normal_casting() {
    let mut game = scenario(P);
    let zahid = put(&mut game, P, "Zahid, Djinn of the Lamp", Zone::Hand);
    let artifact = put(&mut game, P, "Steel Overseer", Zone::Battlefield);
    game.state.objects[artifact as usize].summoning_sick = true;
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 3];
    reject(&mut game, Action::AnnounceCast { card: zahid });
    let alternate = Action::AnnouncePrintedManaAlternative {
        object: game.object_ref(zahid),
        face: CastFace::Normal,
        cost: ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 3,
        },
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    act(&mut game, alternate);
    take_cost(&mut game, artifact);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(artifact).tapped);
    assert_eq!(stats(&game, zahid), (5, 6));
    assert!(game.keywords(zahid).contains(Keywords::FLYING));

    let jodah = put(&mut game, P, "Jodah, Archmage Eternal", Zone::Hand);
    game.state.players[P.index()].mana = [8; 6];
    cast(&mut game, jodah, None);
    settle(&mut game);
    let large = put(&mut game, P, "Slinn Voda, the Rising Deep", Zone::Hand);
    game.state.players[P.index()].mana = [1, 1, 1, 1, 1, 0];
    reject(&mut game, Action::AnnounceCast { card: large });
    choose(
        &mut game,
        |action| matches!(action, Action::AnnounceCastWithManaAlternative { object, provider, .. } if object.card == large && provider.card == jodah),
    );
    if matches!(game.state.pending, Pending::Kicker { .. }) {
        act(&mut game, Action::ChooseKicker { pay: false });
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(large).zone, Zone::Battlefield);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn naru_copies_the_exact_owned_spell_and_boosts_only_other_wizards() {
    let mut game = scenario(P);
    let naru = put(&mut game, P, "Naru Meha, Master Wizard", Zone::Hand);
    let scholar = put(&mut game, P, "Tolarian Scholar", Zone::Battlefield);
    let enemy = put(&mut game, O, "Tolarian Scholar", Zone::Battlefield);
    let shock = spawn(&mut game, P, Card::Shock, Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(O)));
    if game.actor() == Some(O) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, naru, None);
    target(&mut game, Target::Spell(shock));
    reach(&mut game, |g| {
        g.legal_actions().contains(&Action::FinishStackTargets)
    });
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(P),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(game.state.players[O.index()].life, 18);
    assert_eq!(stats(&game, scholar), (3, 4));
    assert_eq!(stats(&game, enemy), (2, 3));
    assert_eq!(stats(&game, naru), (3, 3));
}

#[test]
fn niambi_can_find_the_exact_timebender_in_both_zones() {
    for library in [false, true] {
        let mut game = scenario(P);
        let niambi = put(&mut game, P, "Niambi, Faithful Healer", Zone::Hand);
        let correct = put(
            &mut game,
            P,
            "Teferi, Timebender",
            if library {
                Zone::Library
            } else {
                Zone::Graveyard
            },
        );
        put(
            &mut game,
            P,
            "Teferi, Hero of Dominaria",
            if library {
                Zone::Library
            } else {
                Zone::Graveyard
            },
        );
        cast(&mut game, niambi, None);
        if !game.legal_actions().contains(&Action::ChooseSearchZones {
            library,
            graveyard: !library,
        }) {
            reach(&mut game, |g| {
                g.legal_actions().iter().any(|a| {
                    matches!(
                        a,
                        Action::ChooseOptional { .. } | Action::ChooseSearchZones { .. }
                    )
                })
            });
            if game
                .legal_actions()
                .contains(&Action::ChooseOptional { accept: true })
            {
                act(&mut game, Action::ChooseOptional { accept: true });
            }
        }
        act(
            &mut game,
            Action::ChooseSearchZones {
                library,
                graveyard: !library,
            },
        );
        choose(&mut game, |a| match a {
            Action::ChooseSearch { card } => *card == correct,
            Action::ChooseSearchHand { object } => object.card == correct,
            _ => false,
        });
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        assert_eq!(game.object_view(correct).zone, Zone::Hand);
    }
}

#[test]
fn oath_and_sentinel_return_exact_objects_but_offer_different_choices() {
    let mut game = scenario(P);
    let oath = put(&mut game, P, "Oath of Teferi", Zone::Hand);
    let teferi = put(&mut game, P, "Teferi, Timebender", Zone::Battlefield);
    game.add_counter(teferi, CounterKind::Loyalty, 5);
    let own = spawn(&mut game, P, Card::Forest, Zone::Battlefield);
    cast(&mut game, oath, None);
    let target_land = Action::ChooseTarget {
        target: Target::Card(own),
    };
    reach(&mut game, |g| g.legal_actions().contains(&target_land));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(oath),
        },
    );
    act(&mut game, target_land);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Exile);
    assert_eq!(
        game.object_view(teferi).loyalty_twice_allowed_for,
        Some([true, false])
    );
    let sentinel = put(&mut game, P, "Sentinel of the Pearl Trident", Zone::Hand);
    cast(&mut game, sentinel, None);
    target(&mut game, Target::Card(oath));
    reach(&mut game, |g| {
        g.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    });
    let mut decline = game.clone();
    optional(&mut decline, false);
    settle(&mut decline);
    assert_eq!(decline.object_view(oath).zone, Zone::Battlefield);
    optional(&mut game, true);
    settle(&mut game);
    assert_eq!(game.object_view(oath).zone, Zone::Exile);
    assert_eq!(game.object_view(teferi).loyalty_twice_allowed_for, None);
    step(&mut game, Step::End);
    // Returning Oath causes a fresh mandatory trigger. Let its fresh target be Teferi.
    target(&mut game, Target::Card(teferi));
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
    assert_eq!(game.object_view(oath).zone, Zone::Battlefield);
    assert_eq!(game.object_view(teferi).zone, Zone::Exile);
}

#[test]
fn precognition_and_rona_protect_top_information_and_authorize_only_linked_spells() {
    let mut game = scenario(P);
    let field = put(&mut game, P, "Precognition Field", Zone::Hand);
    let historic = put(&mut game, P, "Candy Trail", Zone::Graveyard);
    let opt = put(&mut game, P, "Opt", Zone::Library);
    let unknown = put(&mut game, P, "Tolarian Scholar", Zone::Library);
    cast(&mut game, field, None);
    settle(&mut game);
    assert!(game.observe(P).known_library_top[P.index()].is_some());
    assert!(game.observe(O).known_library_top[P.index()].is_none());
    reject(&mut game, Action::AnnounceCast { card: unknown });
    announce_ability(&mut game, field, 0);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(unknown).zone, Zone::Exile);
    assert_eq!(
        game.observe(P).known_library_top[P.index()]
            .as_ref()
            .map(|row| row.object),
        Some(game.object_ref(opt)),
    );
    let mut from_top = game.clone();
    act(&mut from_top, Action::AnnounceCast { card: opt });
    pay(&mut from_top);
    assert_eq!(from_top.object_view(opt).zone, Zone::Stack);
    assert_eq!(game.object_view(opt).zone, Zone::Library);
    let mut field_gone = game.clone();
    field_gone.move_object(field, Zone::Graveyard);
    reject(&mut field_gone, Action::AnnounceCast { card: opt });

    let rona = put(&mut game, P, "Rona, Disciple of Gix", Zone::Hand);
    cast(&mut game, rona, None);
    target(&mut game, Target::Card(historic));
    optional(&mut game, true);
    settle(&mut game);
    assert_eq!(game.object_view(historic).zone, Zone::Exile);
    game.state.objects[rona as usize].summoning_sick = false;
    announce_ability(&mut game, rona, 0);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(opt).zone, Zone::Exile);
    for object in [historic, opt] {
        assert!(game.legal_actions().iter().any(|a| matches!(a, Action::AnnounceLinkedPaid { object: exile, source, .. } if exile.card == object && source.card == rona)));
    }
    game.move_object(rona, Zone::Graveyard);
    assert!(
        !game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::AnnounceLinkedPaid { source, .. } if source.card == rona))
    );
}

#[test]
fn both_teferis_use_their_printed_loyalty_delays_and_emblem() {
    let mut game = scenario(P);
    let own = spawn(&mut game, P, Card::Island, Zone::Battlefield);
    let foreign = spawn(&mut game, O, Card::Forest, Zone::Battlefield);
    let hostile = spawn(&mut game, O, Card::HillGiant, Zone::Battlefield);
    let costly = spawn(&mut game, O, Card::GrizzlyBears, Zone::Battlefield);
    let hero = put(&mut game, P, "Teferi, Hero of Dominaria", Zone::Hand);
    let timebender = put(&mut game, P, "Teferi, Timebender", Zone::Hand);
    for id in [hero, timebender] {
        cast(&mut game, id, None);
        settle(&mut game);
    }
    assert_eq!(game.counter_count(hero, CounterKind::Loyalty), 4);
    assert_eq!(game.counter_count(timebender, CounterKind::Loyalty), 5);

    let mut turn = game.clone();
    let opponent_artifact = put(&mut turn, O, "Candy Trail", Zone::Battlefield);
    turn.state.objects[opponent_artifact as usize].tapped = true;
    loyalty(
        &mut turn,
        timebender,
        0,
        Some(Target::Card(opponent_artifact)),
    );
    settle(&mut turn);
    assert!(!turn.object_view(opponent_artifact).tapped);
    let mut time_extra = game.clone();
    time_extra.add_counter(timebender, CounterKind::Loyalty, 4);
    loyalty(&mut time_extra, timebender, 2, None);
    settle(&mut time_extra);
    assert_eq!(
        time_extra
            .observe(P)
            .turn_schedule
            .unwrap()
            .pending
            .last()
            .unwrap()
            .player,
        P
    );
    let mut draw = game.clone();
    loyalty(&mut draw, timebender, 1, None);
    settle(&mut draw);
    assert_eq!(draw.state.players[P.index()].life, 22);
    assert_eq!(draw.state.players[P.index()].cards_drawn_this_turn, 2);

    let mut delayed = game.clone();
    for land in [own, foreign] {
        delayed.state.objects[land as usize].tapped = true;
    }
    loyalty(&mut delayed, hero, 0, None);
    settle(&mut delayed);
    assert_eq!(delayed.state.players[P.index()].cards_drawn_this_turn, 1);
    assert!(delayed.object_view(own).tapped);
    delayed.move_object(hero, Zone::Graveyard);
    step(&mut delayed, Step::End);
    reach(&mut delayed, |g| {
        g.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::SelectLand { .. }))
    });
    for card in [own, foreign] {
        let object = delayed.object_ref(card);
        act(&mut delayed, Action::SelectLand { object });
    }
    assert!(!delayed.object_view(own).tapped && !delayed.object_view(foreign).tapped);

    let mut buried = game.clone();
    loyalty(&mut buried, hero, 1, Some(Target::Card(hostile)));
    settle(&mut buried);
    assert_eq!(
        buried.state.players[O.index()].library.iter().rev().nth(2),
        Some(&hostile)
    );

    game.add_counter(hero, CounterKind::Loyalty, 4);
    loyalty(&mut game, hero, 2, None);
    settle(&mut game);
    assert!(
        game.observe(P)
            .objects
            .iter()
            .any(|row| row.zone == Zone::Command && row.card == Card::from_catalogue_id(12125))
    );
    let divination = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, divination, None);
    target(&mut game, Target::Card(hostile));
    target(&mut game, Target::Card(costly));
    settle(&mut game);
    assert_eq!(game.object_view(hostile).zone, Zone::Exile);
    assert_eq!(game.object_view(costly).zone, Zone::Exile);
}

#[test]
fn antiquities_war_reveals_one_artifact_and_animates_only_current_ones() {
    let mut game = scenario(P);
    let saga = put(&mut game, P, "The Antiquities War", Zone::Hand);
    let artifact = put(&mut game, P, "Candy Trail", Zone::Library);
    let other = put(&mut game, O, "Candy Trail", Zone::Battlefield);
    let animate = put(&mut game, P, "Candy Trail", Zone::Battlefield);
    cast(&mut game, saga, None);
    reach(&mut game, |g| g.observe(P).library_selection.is_some());
    assert!(game.observe(O).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: artifact });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(artifact).zone, Zone::Hand);
    put(&mut game, P, "Candy Trail", Zone::Library);
    step(&mut game, Step::Main1);
    reach(&mut game, |g| {
        g.legal_actions().contains(&Action::FinishLibrarySelection)
    });
    act(&mut game, Action::FinishLibrarySelection);
    step(&mut game, Step::Main1);
    settle(&mut game);
    assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
    assert_ne!(game.object_view(animate).kinds & 1, 0);
    assert_eq!(stats(&game, animate), (5, 5));
    assert_eq!(game.object_view(other).kinds & 1, 0);
}

#[test]
fn mirari_returns_each_printed_kind_and_copies_after_the_final_chapter() {
    let mut game = scenario(P);
    let saga = put(&mut game, P, "The Mirari Conjecture", Zone::Hand);
    let instant = spawn(&mut game, P, Card::Shock, Zone::Graveyard);
    let sorcery = put(&mut game, P, "Divination", Zone::Graveyard);
    cast(&mut game, saga, None);
    target(&mut game, Target::Card(instant));
    settle(&mut game);
    assert_eq!(game.object_view(instant).zone, Zone::Hand);
    step(&mut game, Step::Main1);
    target(&mut game, Target::Card(sorcery));
    settle(&mut game);
    assert_eq!(game.object_view(sorcery).zone, Zone::Hand);
    step(&mut game, Step::Main1);
    settle(&mut game);
    assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
    cast(&mut game, instant, Some(Target::Player(O)));
    reach(&mut game, |g| {
        g.legal_actions().contains(&Action::FinishStackTargets)
    });
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].life, 16);
}

#[test]
fn tiana_offers_the_exact_aura_at_the_next_end_step() {
    let mut game = scenario(P);
    let tiana = put(&mut game, P, "Tiana, Ship's Caretaker", Zone::Battlefield);
    let aura = put(&mut game, P, "Arcane Flight", Zone::Hand);
    let creature = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    let disenchant = put(&mut game, P, "Disenchant", Zone::Hand);
    cast(&mut game, disenchant, Some(Target::Card(aura)));
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    game.move_object(tiana, Zone::Graveyard);
    step(&mut game, Step::End);
    reachable_optional_branches(&mut game, aura);
}

fn reachable_optional_branches(game: &mut Game, expected: CardId) {
    reach(game, |g| {
        g.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    });
    let mut decline = game.clone();
    optional(&mut decline, false);
    settle(&mut decline);
    assert_eq!(decline.object_view(expected).zone, Zone::Graveyard);
    optional(game, true);
    settle(game);
    assert_eq!(game.object_view(expected).zone, Zone::Hand);
}

#[test]
fn time_of_ice_locks_opposing_creatures_and_returns_both_tapped_sides() {
    let mut game = scenario(P);
    let own = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    game.state.objects[own as usize].tapped = true;
    let first = spawn(&mut game, O, Card::HillGiant, Zone::Battlefield);
    let second = spawn(&mut game, O, Card::GrizzlyBears, Zone::Battlefield);
    let saga = put(&mut game, P, "Time of Ice", Zone::Hand);
    cast(&mut game, saga, None);
    target(&mut game, Target::Card(first));
    let mut control_lost_before_resolution = game.clone();
    settle(&mut game);
    assert!(game.object_view(first).tapped);
    let mut enemy_untap = game.clone();
    enemy_untap.state.active = O;
    enemy_untap.untap_active_player();
    assert!(enemy_untap.object_view(first).tapped);

    let mut effect_untap = game.clone();
    effect_untap.restore(&game.snapshot()).unwrap();
    let teferi = put(
        &mut effect_untap,
        P,
        "Teferi, Timebender",
        Zone::Battlefield,
    );
    effect_untap.add_counter(teferi, CounterKind::Loyalty, 5);
    loyalty(&mut effect_untap, teferi, 0, Some(Target::Card(first)));
    settle(&mut effect_untap);
    assert!(
        !effect_untap.object_view(first).tapped,
        "Teferi's ability can untap a creature locked by Time of Ice",
    );

    let saga_ref = game.object_ref(saga);
    control_lost_before_resolution.change_controller(saga_ref, O);
    control_lost_before_resolution.change_controller(saga_ref, P);
    settle(&mut control_lost_before_resolution);
    assert!(control_lost_before_resolution.object_view(first).tapped);
    control_lost_before_resolution.state.active = O;
    control_lost_before_resolution.untap_active_player();
    assert!(!control_lost_before_resolution.object_view(first).tapped);

    let mut control_lost_after_resolution = game.clone();
    control_lost_after_resolution.change_controller(saga_ref, O);
    control_lost_after_resolution.change_controller(saga_ref, P);
    control_lost_after_resolution.state.active = O;
    control_lost_after_resolution.untap_active_player();
    assert!(!control_lost_after_resolution.object_view(first).tapped);

    step(&mut game, Step::Main1);
    target(&mut game, Target::Card(second));
    settle(&mut game);
    step(&mut game, Step::Main1);
    settle(&mut game);
    for id in [own, first, second] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
}
