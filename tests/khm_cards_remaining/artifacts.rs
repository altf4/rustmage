use super::*;

#[test]
fn runed_crown_attaches_its_found_rune_and_both_bonuses_follow_the_equipped_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let crown = put(&mut game, p, "Runed Crown", Zone::Hand);
    let rune = put(&mut game, p, "Rune of Might", Zone::Graveyard);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let next = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let wrong = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, crown, None);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    let mut skip = game.clone();
    act(&mut skip, Action::ChooseOptional { accept: false });
    assert_eq!(skip.object_view(rune).zone, Zone::Graveyard);

    act(&mut game, Action::ChooseOptional { accept: true });
    act(
        &mut game,
        Action::ChooseGraveyardHandLibrarySearchZones {
            graveyard: true,
            hand: false,
            library: false,
        },
    );
    let rng = game.state.rng;
    act(&mut game, Action::ChooseSearch { card: rune });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.state.rng, rng);
    assert_eq!(
        game.object_view(rune).attached_to,
        Some(game.object_ref(crown))
    );
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);

    for (bearer, other) in [(first, next), (next, first)] {
        game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
        act(
            &mut game,
            Action::AnnounceActivate {
                card: crown,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(bearer),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, bearer), (4, 4));
        assert_eq!(stats(&game, other), (2, 2));
        assert!(
            game.object_view(bearer)
                .keywords
                .contains(Keywords::TRAMPLE)
        );
        assert!(!game.object_view(other).keywords.contains(Keywords::TRAMPLE));
    }
}
use rustmage_core::cards::authored::CardRules;

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn pyre_uses_the_paid_bear_and_its_last_battlefield_mana_value() {
    let p = Player::P0;
    let mut game = scenario(p);
    let pyre = put(&mut game, p, "Pyre of Heroes", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let legal = put(&mut game, p, "Taurean Mauler", Zone::Library);
    let wrong_kind = put(&mut game, p, "Inspiring Overseer", Zone::Library);
    let wrong_value = put(&mut game, p, "Grizzly Bears", Zone::Library);
    let mut wrong_time = game.clone();
    wrong_time.state.step = Step::BeginCombat;
    reject(&mut wrong_time, activation(pyre, 0));
    let exact = game.object_ref(bear);
    act(&mut game, activation(pyre, 0));
    for _ in 0..8 {
        match game.state.pending {
            Pending::PayCosts { .. } => pay(&mut game),
            Pending::CastCosts { .. } => {
                choose(&mut game, |a| matches!(a, Action::ChooseCastCost { .. }))
            }
            Pending::AdditionalCost { .. } => {
                act(&mut game, Action::ChooseAdditionalCost { object: exact })
            }
            Pending::Priority => break,
            ref other => panic!("unexpected Pyre payment step {other:?}"),
        }
    }
    assert!(game.object_view(pyre).tapped);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    game.move_object(bear, Zone::Exile);
    passes(&mut game);
    assert!(game.observe(p).search_choice.is_some());
    assert!(game.observe(p.other()).search_choice.is_none());
    for card in [wrong_kind, wrong_value] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: legal });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(legal).zone, Zone::Battlefield);
}

#[test]
fn scorn_effigy_can_be_foretold_in_private_then_cast_for_zero_on_a_later_turn() {
    let p = Player::P1;
    let mut game = scenario(p);
    let effigy = put(&mut game, p, "Scorn Effigy", Zone::Hand);
    let hand = game.object_ref(effigy);
    act(&mut game, Action::AnnounceForetell { object: hand });
    choose(&mut game, |a| matches!(a, Action::PayForetell { .. }));
    let foretold = game.object_ref(effigy);
    assert_ne!(foretold, hand);
    assert_eq!(game.observe(p).foretold_cards[0].object, Some(foretold));
    assert!(game.observe(p.other()).foretold_cards[0].object.is_none());
    let action = Action::AnnounceForetold {
        object: foretold,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut game, action.clone());
    game.state.turn += 1;
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, action);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        act(&mut game, Action::PayCosts { payment: [0; 6] });
    }
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!((receipt.origin, receipt.payment), (Zone::Exile, [0; 6]));
    assert!(receipt.was_foretold);
    settle(&mut game);
    assert_eq!(stats(&game, effigy), (2, 3));
}

#[test]
fn raven_wings_changes_the_current_bearers_stats_keyword_and_added_type() {
    let p = Player::P0;
    let mut game = scenario(p);
    let wings = put(&mut game, p, "Raven Wings", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let elf = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    for (bearer, original, other, power) in [(bear, "Bear", elf, 3), (elf, "Elf", bear, 2)] {
        act(&mut game, activation(wings, 0));
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(bearer),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        settle(&mut game);
        let affected = game.object_view(bearer);
        assert_eq!(affected.power, power);
        assert!(affected.has_subtype(original) && affected.has_subtype("Bird"));
        assert!(affected.keywords.contains(Keywords::FLYING));
        assert!(!game.object_view(other).has_subtype("Bird"));
        assert!(!game.object_view(other).keywords.contains(Keywords::FLYING));
    }
    game.move_object(wings, Zone::Graveyard);
    assert_eq!(stats(&game, elf), (1, 1));
}

#[test]
fn a_replicating_ring_resets_the_night_counter_family_and_creates_eight_snow_artifacts() {
    let p = Player::P1;
    let mut game = scenario(p);
    let ring = put(&mut game, p, "Replicating Ring", Zone::Battlefield);
    assert!(game.object_view(ring).snow);
    game.add_counter(ring, CounterKind::Night, 6);
    game.add_counter(ring, CounterKind::Charge, 1);
    for expected in [7, 0] {
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.counter_count(ring, CounterKind::Night), expected);
        assert_eq!(game.counter_count(ring, CounterKind::Charge), 1);
        let tokens: Vec<_> = game
            .controlled_token_ids(p)
            .map(|id| game.object_view(id))
            .collect();
        assert_eq!(tokens.len(), if expected == 0 { 8 } else { 0 });
        assert!(
            tokens
                .iter()
                .all(|token| token.card == Card::from_catalogue_id(9304) && token.snow)
        );
    }
}

#[test]
fn the_crewed_karve_privately_offers_its_top_land_and_does_not_spend_the_land_play() {
    let p = Player::P0;
    let mut game = scenario(p);
    let karve = put(&mut game, p, "Raiders' Karve", Zone::Battlefield);
    let pilot = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let top = put(&mut game, p, "Forest", Zone::Library);
    assert!(!game.object_view(karve).is_creature());
    act(&mut game, activation(karve, 0));
    let object = game.object_ref(pilot);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert_eq!(stats(&game, karve), (4, 4));
    assert!(game.object_view(pilot).tapped);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: karve });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    let view = game.observe(p).library_selection.unwrap();
    assert!(!view.public && view.remaining.iter().any(|object| object.id == top));
    assert!(
        game.observe(p.other())
            .library_selection
            .is_none_or(|view| view.remaining.is_empty())
    );
    let mut declined = game.clone();
    act(&mut declined, Action::FinishLibrarySelection);
    assert_eq!(declined.object_view(top).zone, Zone::Library);
    act(&mut game, Action::SelectLibrary { card: top });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(top).zone, Zone::Battlefield);
    assert!(game.object_view(top).tapped && !game.state.land_played);
}

#[test]
fn axgard_armory_pays_all_costs_and_reveals_at_most_one_card_for_each_role() {
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let armory = put(&mut game, p, "Axgard Armory", Zone::Hand);
    let aura = put(&mut game, p, "Pacifism", Zone::Library);
    let other_aura = put(&mut game, p, "Witness Protection", Zone::Library);
    let gear = put(&mut game, p, "Short Bow", Zone::Library);
    act(&mut game, Action::PlayLand { card: armory });
    assert!(game.object_view(armory).tapped);
    game.state.objects[armory as usize].tapped = false;
    land_mana_for(&mut game.clone(), armory, 0, false);
    game.state.players[p.index()].mana = [1, 0, 0, 1, 0, 1];
    reject(&mut game, activation(armory, 1));
    game.state.players[p.index()].mana = [1, 0, 0, 2, 0, 1];
    act(&mut game, activation(armory, 1));
    pay(&mut game);
    assert_eq!(game.object_view(armory).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    passes(&mut game);
    assert!(game.observe(p.other()).search_choice.is_none());
    act(&mut game, Action::ChooseSearch { card: aura });
    reject(&mut game, Action::ChooseSearch { card: other_aura });
    act(&mut game, Action::ChooseSearch { card: gear });
    act(&mut game, Action::FinishSearch);
    assert!(
        game.observe(p.other())
            .known_hand
            .contains(&game.object_ref(aura))
    );
    assert!(
        game.observe(p.other())
            .known_hand
            .contains(&game.object_ref(gear))
    );
    assert_eq!(game.object_view(other_aura).zone, Zone::Library);
}

const NONHAND_CASTS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OwnTurnGraveyardFlashbackExceptSubtype("Lesson"),
            StaticAbilityFragment::CastFromLibraryTop(CastFilter::Creature),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn weathered_runestone_blocks_both_routes_without_blocking_land_or_hand_plays() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &NONHAND_CASTS)]);
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let flashback = put(&mut game, p, "Opt", Zone::Graveyard);
    let grave_creature = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let top = put(&mut game, p, "Llanowar Elves", Zone::Library);
    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    let hand = put(&mut game, p, "Llanowar Elves", Zone::Hand);
    let flashback = Action::AnnounceGrantedFlashback {
        card: flashback,
        flash_surcharge: false,
    };
    assert!(game.legal_actions().contains(&flashback));
    assert!(game.legal_actions().iter().any(
        |a| matches!(a, Action::Cast { card, .. } | Action::AnnounceCast { card } if *card == top)
    ));
    let barrier = put(
        &mut game,
        p.other(),
        "Weathered Runestone",
        Zone::Battlefield,
    );
    reject(&mut game, flashback.clone());
    assert!(!game.legal_actions().iter().any(
        |a| matches!(a, Action::Cast { card, .. } | Action::AnnounceCast { card } if *card == top)
    ));
    assert!(!game.move_object(grave_creature, Zone::Battlefield).moved);
    assert!(!game.move_object(top, Zone::Battlefield).moved);
    assert!(game.move_object(land, Zone::Battlefield).moved);
    cast(&mut game, hand, None);
    settle(&mut game);
    assert!(game.on_battlefield(hand));
    game.move_object(barrier, Zone::Graveyard);
    assert!(game.legal_actions().contains(&flashback));
}
