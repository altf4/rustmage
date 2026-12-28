//! Amonkhet resolution-time amounts and public object choices.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const THRONE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLifeScaled(
            PlayerSet::Opponent,
            AmountValue::ControllerTappedCreatures,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn tapped_creature_loss_counts_at_resolution() {
    let player = Player::P0;
    let throne = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(throne, &THRONE)]);
    let mut game = scenario(player);
    spawn(&mut game, player, throne, Zone::Battlefield);
    let ready_in_response = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let stays_tapped = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    for id in [ready_in_response, stays_tapped, opposing, land] {
        game.state.objects[id as usize].tapped = true;
    }
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let untap = put(&mut game, player, "Stony Strength", Zone::Hand);

    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    act(&mut game, Action::TapMana { card: forest });
    cast(&mut game, untap, Some(Target::Card(ready_in_response)));
    settle(&mut game);

    assert!(!game.object_view(ready_in_response).tapped);
    assert!(game.object_view(stays_tapped).tapped);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[player.other().index()].life, 19);
}

const GLYPH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FirstTargetedByEitherPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterRelated],
    }],
    ..CardRules::EMPTY
};

#[test]
fn first_targeting_from_either_seat_counters_only_that_stack_item() {
    let player = Player::P0;
    let creature = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &GLYPH)]);
    for first_actor in [player, player.other()] {
        let mut game = scenario(player);
        let glyph = spawn(&mut game, player, creature, Zone::Battlefield);
        let first = put(&mut game, first_actor, "Giant Growth", Zone::Hand);
        let second = put(&mut game, first_actor.other(), "Giant Growth", Zone::Hand);
        if first_actor != player {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, first, Some(Target::Card(glyph)));
        settle(&mut game);
        assert_eq!(game.stats(glyph).power, 2);
        if game.actor() != Some(first_actor.other()) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, second, Some(Target::Card(glyph)));
        settle(&mut game);
        assert_eq!(game.stats(glyph).power, 5);
    }
}

const EMBALM_COPY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::BattlefieldWithEmbalmExceptions,
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cycling: false,
        cost: ActivationCost {
            generic: 3,
            colored: [0, 2, 0, 0, 0, 0],
            mana_component: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateEmbalmedSourceCopy],
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn enter_embalm_copy(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn actual_embalmed_entrant_applies_white_zombie_and_free_mana_cost_after_copy_choice() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Mirror Image").unwrap(), &EMBALM_COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = put(&mut game, player, "Mirror Image", Zone::Graveyard);
    let donor = put(
        &mut game,
        player.other(),
        "Gigantosaurus",
        Zone::Battlefield,
    );
    enter_embalm_copy(&mut game, card);

    let object = Some(game.object_ref(donor));
    act(&mut game, Action::ChooseEntryCopy { object });
    settle(&mut game);
    let token = game.controlled_token_ids(player).next().unwrap();
    let view = game.object_view(token);
    assert_eq!(view.card, Card::from_name("Gigantosaurus").unwrap());
    assert_eq!(view.colors, 1 << ChoiceColor::White.index());
    assert!(view.has_subtype("Dinosaur"));
    assert!(view.has_subtype("Zombie"));
    assert_eq!(game.object_mana_value(token), 0);
}

const DAWN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnOwnGraveyardCreaturesWithPowerAtMost(2)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn graveyard_recovery_uses_current_power_in_that_zone() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &DAWN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let dawn = spawn(&mut game, player, spell, Zone::Hand);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let goyf = put(&mut game, player, "Tarmogoyf", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    let giant = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Grizzly Bears", Zone::Graveyard);
    cast(&mut game, dawn, None);

    let mut unchanged = game.clone();
    settle(&mut unchanged);
    for card in [bear, goyf] {
        assert_eq!(unchanged.object_view(card).zone, Zone::Hand);
    }
    for card in [land, giant, foreign] {
        assert_eq!(unchanged.object_view(card).zone, Zone::Graveyard);
    }

    let response = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, response, Some(Target::Player(player.other())));
    settle(&mut game);
    assert_eq!(game.object_view(goyf).zone, Zone::Graveyard);
    assert_eq!(game.object_view(bear).zone, Zone::Hand);
}

const CRUEL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SacrificeOrLoseLife {
            players: PlayerSet::Opponent,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1 | 64,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            life: 5,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn life_loss_fallback_cannot_be_chosen_over_a_legal_sacrifice() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &CRUEL)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let cruelty = spawn(&mut game, player, spell, Zone::Hand);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    cast(&mut game, cruelty, None);
    let mut no_creature = game.clone();
    settle(&mut no_creature);
    assert_eq!(no_creature.state.players[opponent.index()].life, 15);

    let bear = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(opponent));
    reject(&mut game, Action::DeclineEffectPayment);
    let land = game.object_ref(land);
    reject(&mut game, Action::Sacrifice { object: land });
    let object = game.object_ref(bear);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

const TRESPASSER: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Player {
        opponent_only: false,
    }))),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEntersUnderEnchantedPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::EventPlayer, 1),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    extras: &rustmage_core::cards::authored::CardExtras {
        enchant_player: true,
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn aura_drains_once_per_creature_entering_under_its_enchanted_player() {
    let aura = Card::from_name("Torment of Scarabs").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &TRESPASSER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let curse = spawn(&mut game, player, aura, Zone::Hand);
    let ours = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let theirs = put(&mut game, opponent, "Raise the Alarm", Zone::Hand);
    cast(&mut game, curse, Some(Target::Player(opponent)));
    settle(&mut game);
    cast(&mut game, ours, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);

    act(&mut game, Action::Pass);
    cast(&mut game, theirs, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[opponent.index()].life, 18);
}

const OPTIONAL_COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::May { skip: 1 },
            Instruction::PutCountersScaled {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                amount: AmountValue::Fixed(1),
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn scaled_positive_counter_placement_cannot_be_offered_under_solemnity() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &OPTIONAL_COUNTER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Solemnity", Zone::Battlefield);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let action = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, action, Some(Target::Card(creature)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(
        game.object_view(creature)
            .counters
            .get(CounterKind::MinusOne),
        0
    );
}

#[test]
fn unrelated_token_copy_does_not_reapply_embalm_exceptions_to_a_new_donor() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Mirror Image").unwrap(), &EMBALM_COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = put(&mut game, player, "Mirror Image", Zone::Graveyard);
    let donor = put(&mut game, player, "Gigantosaurus", Zone::Battlefield);
    enter_embalm_copy(&mut game, card);
    let initial = game.observe(player).entry_copy.unwrap();
    assert!(initial.embalmed);
    act(&mut game, Action::ChooseEntryCopy { object: None });
    settle(&mut game);
    let embalmed = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(game.object_mana_value(embalmed), 0);
    assert!(game.object_view(embalmed).has_subtype("Zombie"));

    let spell = put(&mut game, player, "Quasiduplicate", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(embalmed)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let copied = game.observe(player).entry_copy.unwrap();
    assert!(!copied.embalmed);
    let object = Some(game.object_ref(donor));
    act(&mut game, Action::ChooseEntryCopy { object });
    settle(&mut game);
    let token = game
        .controlled_token_ids(player)
        .find(|id| *id != embalmed)
        .unwrap();
    let view = game.object_view(token);
    assert_eq!(view.colors, 1 << ChoiceColor::Green.index());
    assert!(view.has_subtype("Dinosaur"));
    assert!(!view.has_subtype("Zombie"));
    assert_eq!(game.object_mana_value(token), 5);
}

#[test]
fn doubled_embalm_entrants_each_keep_copiable_exceptions() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Mirror Image").unwrap(), &EMBALM_COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = put(&mut game, player, "Mirror Image", Zone::Graveyard);
    let donor = put(&mut game, player, "Gigantosaurus", Zone::Battlefield);
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    enter_embalm_copy(&mut game, card);

    let donor_ref = game.object_ref(donor);
    let first = game.observe(player).entry_copy.unwrap();
    assert!(first.embalmed);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(donor_ref),
        },
    );
    let second = game.observe(player).entry_copy.unwrap();
    assert_ne!(first.entrant, second.entrant);
    assert!(second.embalmed);
    assert!(
        !second
            .candidates
            .iter()
            .any(|candidate| candidate.card == first.entrant.card)
    );
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(donor_ref),
        },
    );
    assert_eq!(game.state.pending, Pending::EntryTimestamp { player });
    act(
        &mut game,
        Action::ChooseEntryTimestamp {
            object: first.entrant,
        },
    );
    settle(&mut game);

    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 2);
    assert!(tokens.contains(&first.entrant.card));
    assert!(tokens.contains(&second.entrant.card));
    let spell = put(&mut game, player, "Quasiduplicate", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(tokens[0])));
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(player).count(), 4);
    for token in game.controlled_token_ids(player) {
        let view = game.object_view(token);
        assert_eq!(view.colors, 1 << ChoiceColor::White.index());
        assert!(view.has_subtype("Dinosaur"));
        assert!(view.has_subtype("Zombie"));
        assert_eq!(game.object_mana_value(token), 0);
    }
}

#[test]
fn embalmed_copy_of_a_crewed_vehicle_does_not_gain_a_zombie_subtype() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Mirror Image").unwrap(), &EMBALM_COPY)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Mirror Image", Zone::Graveyard);
    let donor = put(&mut game, opponent, "Sky Skiff", Zone::Battlefield);
    let enemy_rider = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let own_rider = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let crew = |game: &mut Game, card, rider| {
        act(
            game,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        let object = game.object_ref(rider);
        act(game, Action::ChooseCrewer { object });
        act(game, Action::FinishCrew);
        settle(game);
    };
    act(&mut game, Action::Pass);
    crew(&mut game, donor, enemy_rider);
    assert!(game.object_view(donor).is_creature());

    enter_embalm_copy(&mut game, source);
    let object = Some(game.object_ref(donor));
    act(&mut game, Action::ChooseEntryCopy { object });
    settle(&mut game);
    let copy = game.controlled_token_ids(player).next().unwrap();
    assert!(!game.object_view(copy).is_creature());
    assert!(game.object_view(copy).has_subtype("Vehicle"));
    assert_eq!(
        game.object_view(copy).colors,
        1 << ChoiceColor::White.index()
    );
    assert_eq!(game.object_mana_value(copy), 0);
    assert!(!game.object_view(copy).has_subtype("Zombie"));
    crew(&mut game, copy, own_rider);
    assert!(game.object_view(copy).is_creature());
    assert!(!game.object_view(copy).has_subtype("Zombie"));
}

fn resolve_akh_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn renewed_faith_omits_only_prohibited_life_gain_choices() {
    let player = Player::P0;
    for (provider, controller, gain) in [
        (Some("Rampaging Ferocidon"), player.other(), 0),
        (Some("Knight of Dusk's Shadow"), player.other(), 0),
        (Some("Knight of Dusk's Shadow"), player, 2),
        (Some("The Wind Crystal"), player, 4),
        (None, player, 2),
    ] {
        let mut game = scenario(player);
        if let Some(name) = provider {
            put(&mut game, controller, name, Zone::Battlefield);
        }
        let faith = put(&mut game, player, "Renewed Faith", Zone::Hand);
        let draw = put(&mut game, player, "Plains", Zone::Library);
        let starting_life = game.state.players[player.index()].life;
        act(
            &mut game,
            Action::AnnounceActivate {
                card: faith,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut game);
        resolve_akh_top(&mut game);
        assert_eq!(game.object_view(faith).zone, Zone::Graveyard);
        assert_eq!(game.object_view(draw).zone, Zone::Library);

        for accept in [false, true] {
            let action = Action::ChooseOptional { accept };
            assert_eq!(
                game.legal_actions().contains(&action),
                gain > 0,
                "{provider:?}, controller {controller:?}"
            );
            let mut branch = game.clone();
            if gain > 0 {
                let index = game
                    .legal_actions()
                    .iter()
                    .position(|a| a == &action)
                    .unwrap();
                let snapshot = branch.snapshot();
                branch.apply_index(player, game.revision(), index).unwrap();
                let mut raw = game.clone();
                act(&mut raw, action);
                assert_eq!(branch.snapshot(), raw.snapshot());
                branch.restore(&snapshot).unwrap();
                assert_eq!(branch.snapshot(), game.snapshot());
                branch
                    .apply_index(player, branch.revision(), index)
                    .unwrap();
            } else {
                reject(&mut branch, action);
            }
            settle(&mut branch);
            assert_eq!(branch.object_view(draw).zone, Zone::Hand);
            assert_eq!(
                branch.state.players[player.index()].life,
                starting_life + if accept { gain } else { 0 }
            );
        }
    }
}

#[test]
fn angel_of_sanctions_omits_exile_after_its_source_leaves() {
    let player = Player::P0;
    for response in [Some("Unsummon"), Some("Slip Out the Back"), None] {
        let mut game = scenario(player);
        let angel = put(&mut game, player, "Angel of Sanctions", Zone::Hand);
        let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        cast(&mut game, angel, None);
        resolve_akh_top(&mut game);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        let source = game.object_ref(angel);
        if let Some(name) = response {
            let spell = put(&mut game, player, name, Zone::Hand);
            cast(&mut game, spell, Some(Target::Card(angel)));
            resolve_akh_top(&mut game);
        }
        let source_present = response != Some("Unsummon");
        assert_eq!(game.object_ref(angel) == source, source_present);
        if response == Some("Slip Out the Back") {
            assert_eq!(game.object_view(angel).zone, Zone::PhasedOut);
        }
        resolve_akh_top(&mut game);
        let action = Action::ChooseOptional { accept: true };
        if source_present {
            let mut decline = game.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            assert!(decline.on_battlefield(target));
            act(&mut game, action);
            assert_eq!(game.object_view(target).zone, Zone::Exile);
        } else {
            reject(&mut game, action);
            reject(&mut game, Action::ChooseOptional { accept: false });
            assert_eq!(game.state.pending, Pending::Priority);
            assert!(game.on_battlefield(target));
        }
    }
}

#[test]
fn binding_mummy_omits_tapping_an_already_tapped_target() {
    let player = Player::P0;
    for (initially_tapped, tap_in_response) in [(true, false), (false, true), (false, false)] {
        let mut game = scenario(player);
        put(&mut game, player, "Binding Mummy", Zone::Battlefield);
        let zombie = put(&mut game, player, "Walking Corpse", Zone::Hand);
        let artifact = put(&mut game, player.other(), "Mind Stone", Zone::Battlefield);
        game.state.objects[artifact as usize].tapped = initially_tapped;
        cast(&mut game, zombie, None);
        resolve_akh_top(&mut game);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(artifact),
            },
        );
        if tap_in_response {
            act(&mut game, Action::Pass);
            act(
                &mut game,
                Action::ActivateMana {
                    card: artifact,
                    ability: 0,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                    production: [0, 0, 0, 0, 0, 1],
                },
            );
            resolve_akh_top(&mut game);
        } else {
            resolve_akh_top(&mut game);
        }
        if initially_tapped || tap_in_response {
            reject(&mut game, Action::ChooseOptional { accept: true });
            reject(&mut game, Action::ChooseOptional { accept: false });
            assert_eq!(game.state.pending, Pending::Priority);
        } else {
            let mut decline = game.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            assert!(!decline.object_view(artifact).tapped);
            act(&mut game, Action::ChooseOptional { accept: true });
        }
        assert!(game.object_view(artifact).tapped);
    }
}
