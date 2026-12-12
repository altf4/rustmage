//! A mandatory graveyard land return and a live land-creature stat bonus.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::engine::*;

const BONUSES: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ControlledCreatureKindBonus {
        other: false,
        kinds: 2,
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    }],
}];
const TURTLE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
            Instruction::ChooseOwnGraveyardLandReturn { tapped: true },
        ],
    }],
    static_groups: BONUSES,
    ..CardRules::EMPTY
};
const POWER_LAND: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::SourcePower {
            color: 5,
        })],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn clear_library(game: &mut Game, player: Player) {
    for id in game.state.players[player.index()].library.clone() {
        game.move_object(id, Zone::Exile);
    }
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn select(game: &Game, id: CardId) -> Action {
    Action::SelectLand {
        object: game.object_ref(id),
    }
}

#[test]
fn stolen_graveyard_land_gets_an_exact_removable_departure_replacement() {
    const LANDS: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 2,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }));
    const RECOVERY: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                tap: true,
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            })),
            program: &[
                Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3)),
                Instruction::CaptureEntryResult,
                Instruction::ChooseTargetPlayerGraveyardLandReturn { tapped: true },
                Instruction::GrantEntryResultPermanentAbility(
                    SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
                ),
            ],
            sorcery: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };
    const BLANK: CardRules = CardRules {
        effect: Effect::Spell(LANDS, &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn]),
        ..CardRules::EMPTY
    };
    const DESTROY: CardRules = CardRules {
        effect: Effect::Spell(LANDS, &[Instruction::Destroy]),
        ..CardRules::EMPTY
    };
    const SHUFFLE_LAND: CardRules = CardRules {
        effect: Effect::Land,
        extras: &CardExtras {
            zone_replacement: Some(ZoneReplacementRule::RevealShuffleSelf),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const LINKED: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            zone_replacement: Some(
                ZoneReplacementRule::ExileUncontrolledOpponentGraveyardCardsLinked,
            ),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (card("Soul-Guide Lantern"), &RECOVERY),
        (card("Opt"), &BLANK),
        (card("Shock"), &DESTROY),
        (card("Mountain"), &SHUFFLE_LAND),
        (card("Rest in Peace"), &LINKED),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Soul-Guide Lantern", Zone::Battlefield);
    let own = put(&mut game, player, "Plains", Zone::Graveyard);
    let old = put(&mut game, opponent, "Mountain", Zone::Graveyard);
    let fresh = put(&mut game, opponent, "Island", Zone::Library);
    let first = put(&mut game, opponent, "Bear Cub", Zone::Library);
    let second = put(&mut game, opponent, "Grizzly Bears", Zone::Library);
    let library_ref = game.object_ref(fresh);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    pay(&mut game);
    let donor = game.object_ref(source);
    assert!(game.object_view(source).tapped);
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    assert_ne!(game.object_ref(source), donor);
    resolve_top(&mut game);
    let graveyard_ref = game.object_ref(fresh);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    let options = game.observe(player).effect_choice.unwrap();
    assert_eq!(options.candidates, [game.object_ref(old), graveyard_ref]);
    assert!(!options.optional);
    reject(&mut game, Action::FinishLandSelection);
    reject(
        &mut game,
        Action::SelectLand {
            object: library_ref,
        },
    );
    let own_action = select(&game, own);
    reject(&mut game, own_action);

    let saved = game.snapshot();
    let action = select(&game, fresh);
    let index = game
        .legal_actions()
        .iter()
        .position(|row| *row == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    let old_action = select(&indexed, old);
    act(&mut indexed, old_action);
    assert_eq!(indexed.object_view(old).zone, Zone::Battlefield);
    assert!(indexed.object_view(old).tapped);
    assert_eq!(indexed.object_view(fresh).zone, Zone::Graveyard);
    let destroy = put(&mut indexed, player, "Shock", Zone::Hand);
    cast(&mut indexed, destroy, Some(Target::Card(old)));
    resolve_top(&mut indexed);
    assert_eq!(indexed.actor(), Some(player));
    act(
        &mut indexed,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::RevealShuffle,
        },
    );
    assert_eq!(indexed.object_view(old).zone, Zone::Exile);

    indexed.restore(&saved).unwrap();
    zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(Some(graveyard_ref)));
    act(&mut indexed, action);
    zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(None));
    assert_eq!(indexed.object_view(fresh).zone, Zone::Exile);
    assert!(indexed.observe(player).self_granted_abilities.is_none());

    let land = game.object_view(fresh);
    let exact = land.reference;
    assert_eq!(
        (land.zone, land.controller, land.owner),
        (Zone::Battlefield, player, opponent)
    );
    assert!(land.tapped);
    let rows = game.observe(player).self_granted_abilities.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].recipient, exact);
    assert_eq!(rows[0].expires_turn, None);
    game.move_object(source, Zone::Graveyard);
    let goal = FundingGoal {
        actor: player,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    for destination in [Zone::Hand, Zone::Graveyard] {
        let projected = FundingState::from_game(&game, &goal);
        assert!(
            projected.cost_departures(&[exact], destination, &mut |world| {
                assert_eq!(world.object(fresh).zone, Zone::Exile);
                true
            })
        );
    }
    for destination in [Zone::Hand, Zone::Library, Zone::Graveyard, Zone::Exile] {
        let mut branch = game.clone();
        branch.change_controller(exact, opponent);
        branch.move_object(fresh, destination);
        assert_eq!(branch.object_view(fresh).zone, Zone::Exile);
        branch.move_object(fresh, Zone::Battlefield);
        assert_ne!(branch.object_ref(fresh), exact);
        branch.move_object(fresh, Zone::Hand);
        assert_eq!(branch.object_view(fresh).zone, Zone::Hand);
    }

    let mut blanked = game.clone();
    let blank = put(&mut blanked, player, "Opt", Zone::Hand);
    cast(&mut blanked, blank, Some(Target::Card(fresh)));
    settle(&mut blanked);
    assert!(!blanked.observe(player).self_granted_abilities.unwrap()[0].available);
    blanked.move_object(fresh, Zone::Hand);
    assert_eq!(blanked.object_view(fresh).zone, Zone::Hand);

    let provider = put(&mut game, player, "Rest in Peace", Zone::Battlefield);
    let provider = game.object_ref(provider);
    game.change_controller(exact, opponent);
    let destroy = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(fresh)));
    resolve_top(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    let linked = ZoneReplacementKind::ExileLinked { source: provider };
    let options = game.observe(opponent).zone_replacement_choice.unwrap();
    assert_eq!(options.choices, [ZoneReplacementKind::Exile, linked]);
    let mut plain = game.clone();
    act(
        &mut plain,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Exile,
        },
    );
    settle(&mut plain);
    assert_eq!(plain.object_view(fresh).zone, Zone::Exile);
    assert!(plain.linked_exile_for_origin(provider, None).is_empty());
    act(&mut game, Action::ChooseZoneReplacement { effect: linked });
    settle(&mut game);
    assert_eq!(game.object_view(fresh).zone, Zone::Exile);
    assert_eq!(
        game.linked_exile_for_origin(provider, None),
        [game.object_ref(fresh)]
    );
}

#[test]
fn entry_mills_before_one_mandatory_choice_from_the_whole_owned_graveyard() {
    let _rules = fixture_rules::activate(&[(card("Hill Giant"), &TURTLE)]);
    let player = Player::P0;
    let mut parent = scenario(player);
    clear_library(&mut parent, player);
    let source = put(&mut parent, player, "Hill Giant", Zone::Hand);
    let old = put(&mut parent, player, "Plains", Zone::Graveyard);
    let fresh = put(&mut parent, player, "Forest", Zone::Library);
    let one = put(&mut parent, player, "Opt", Zone::Library);
    let two = put(&mut parent, player, "Shock", Zone::Library);
    let hand = put(&mut parent, player, "Mountain", Zone::Hand);
    let foreign = put(&mut parent, player.other(), "Island", Zone::Graveyard);
    let fresh_before = parent.object_ref(fresh);

    cast(&mut parent, source, None);
    resolve_top(&mut parent);
    assert_eq!(parent.object_view(source).zone, Zone::Battlefield);
    resolve_top(&mut parent);
    assert_eq!(parent.object_view(one).zone, Zone::Graveyard);
    assert_eq!(parent.object_view(two).zone, Zone::Graveyard);
    let fresh_after = parent.object_ref(fresh);
    assert_ne!(fresh_before, fresh_after);
    for viewer in [player, player.other()] {
        let view = parent.observe(viewer).effect_choice.unwrap();
        assert!(!view.optional);
        assert_eq!(view.required[player.index()], 1);
        assert_eq!(view.candidates, [parent.object_ref(old), fresh_after]);
    }
    reject(&mut parent, Action::FinishLandSelection);
    reject(
        &mut parent,
        Action::SelectLand {
            object: fresh_before,
        },
    );
    for invalid in [hand, foreign, one] {
        let action = select(&parent, invalid);
        reject(&mut parent, action);
    }

    let action = select(&parent, fresh);
    let index = parent
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let saved = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    act(&mut raw, action);
    indexed
        .apply_index(player, parent.revision(), index)
        .unwrap();
    for branch in [&raw, &indexed] {
        assert_eq!(branch.object_view(fresh).zone, Zone::Battlefield);
        assert!(branch.object_view(fresh).tapped);
        assert_eq!(branch.object_view(old).zone, Zone::Graveyard);
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());

    raw.restore(&saved).unwrap();
    let action = select(&raw, old);
    act(&mut raw, action);
    assert_eq!(raw.object_view(old).zone, Zone::Battlefield);
    assert!(raw.object_view(old).tapped);
    assert_eq!(raw.object_view(fresh).zone, Zone::Graveyard);
    assert_eq!(parent.snapshot(), saved);
}

#[test]
fn attack_returns_an_old_land_after_an_empty_mill_and_cannot_return_exiled_mill() {
    let _rules = fixture_rules::activate(&[(card("Hill Giant"), &TURTLE)]);
    let player = Player::P1;
    for exile_mill in [false, true] {
        let mut game = scenario(player);
        clear_library(&mut game, player);
        let turtle = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let candidate = if exile_mill {
            put(
                &mut game,
                player.other(),
                "Rest in Peace",
                Zone::Battlefield,
            );
            put(&mut game, player, "Plains", Zone::Library)
        } else {
            put(&mut game, player, "Plains", Zone::Graveyard)
        };
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: turtle });
        act(&mut game, Action::FinishAttackers);
        resolve_top(&mut game);
        if exile_mill {
            assert!(game.observe(player).effect_choice.is_none());
            assert_eq!(game.object_view(candidate).zone, Zone::Exile);
        } else {
            reject(&mut game, Action::FinishLandSelection);
            let action = select(&game, candidate);
            act(&mut game, action);
            assert_eq!(game.object_view(candidate).zone, Zone::Battlefield);
            assert!(game.object_view(candidate).tapped);
        }
    }
}

fn animate(game: &mut Game, land: CardId) {
    game.change_object_form(
        game.object_ref(land),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        AnimationTypeMode::AddCreature,
    );
}

#[test]
fn the_live_bonus_tracks_type_control_and_abilities_in_play_and_funding() {
    let _rules = fixture_rules::activate(&[
        (card("Hill Giant"), &TURTLE),
        (card("Crystal Grotto"), &POWER_LAND),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Crystal Grotto", Zone::Battlefield);
    let plain_land = put(&mut game, player, "Crystal Grotto", Zone::Battlefield);
    let foreign = put(
        &mut game,
        player.other(),
        "Crystal Grotto",
        Zone::Battlefield,
    );
    let plain_creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, player, "Adaptive Automaton", Zone::Hand);
    game.state.objects[plain_land as usize].tapped = true;
    game.state.players[player.index()].mana = [0; 6];
    let cast = Action::AnnounceCast { card: spell };
    animate(&mut game, land);
    animate(&mut game, foreign);
    reject(&mut game, cast.clone());
    let turtle = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let expected = Stats {
        power: 3,
        toughness: 3,
    };
    assert_eq!(game.stats(land), expected);
    assert_eq!(game.stats(foreign).power, 2);
    assert_eq!(game.stats(plain_creature).power, 2);
    assert_eq!(game.stats(plain_land).power, 0);

    let mut transferred = game.clone();
    transferred.change_controller(transferred.object_ref(turtle), player.other());
    assert_eq!(transferred.stats(land).power, 2);
    assert_eq!(transferred.stats(foreign), expected);
    reject(&mut transferred, cast.clone());

    let mut stripped = game.clone();
    stripped.remove_abilities_exact(
        &[stripped.object_ref(turtle)],
        stripped.object_ref(foreign),
        player.other(),
        AnimationDuration::EndOfTurn,
    );
    assert_eq!(stripped.stats(land).power, 2);
    reject(&mut stripped, cast.clone());

    act(&mut game, cast);
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == land),
    );
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 0, 0, 3]);
    pay(&mut game);
    resolve_top(&mut game);
    choose(&mut game, |action| {
        matches!(action, Action::ChooseEntryValue { .. })
    });
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
}
