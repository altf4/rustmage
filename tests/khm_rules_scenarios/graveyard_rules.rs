use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const CHOSEN_TYPE_RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseCreatureType,
            Instruction::IfSpellWasForetold { skip: 2 },
            Instruction::ReturnChosenCreatureTypeFromGraveyard,
            Instruction::Skip(1),
            Instruction::ReturnUpToChosenCreatureTypeFromGraveyard(2),
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const UPKEEP_EXILE: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileGraveyardCardsThenSkip { amount: 2, skip: 2 },
            Instruction::SacrificeSource,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

const OWN_UPKEEP: TriggerCondition = TriggerCondition::AtStep {
    step: TriggerStep::Upkeep,
    relation: CastRelation::You,
    guard: StepGuard::Always,
};
const DAMAGE_OPPONENT: &[Instruction] = &[Instruction::DamagePlayers(PlayerSet::Opponent, 2)];
const GIANT_UPKEEP: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[
        TriggeredAbility {
            condition: OWN_UPKEEP,
            targets: TargetPlan::NONE,
            program: DAMAGE_OPPONENT,
        },
        TriggeredAbility {
            condition: TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::When {
                    guard: StepGuard::ControlsPermanentSubtypeAny(&["Giant"]),
                    event: &OWN_UPKEEP,
                },
            },
            targets: TargetPlan::NONE,
            program: DAMAGE_OPPONENT,
        },
    ],
    ..CardRules::EMPTY
};

const SHUFFLE_EACH_GRAVEYARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ShuffleFromEachGraveyard,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                kinds: 0,
                keywords: Keywords::NONE,
                other: false,
                source_only: false,
                nonland: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 3,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn a_nonforetold_return_chooses_at_most_two_but_a_foretold_return_takes_the_whole_cohort() {
    let spell = Card::from_name("Day of Judgment").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &CHOSEN_TYPE_RETURN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = put(&mut game, player, spell.name(), Zone::Hand);
    let bears = std::array::from_fn::<_, 3, _>(|_| {
        put(&mut game, player, "Grizzly Bears", Zone::Graveyard)
    });
    let enemy = put(&mut game, player.other(), "Grizzly Bears", Zone::Graveyard);
    let nonmember = put(&mut game, player, "Savannah Lions", Zone::Graveyard);
    let noncreature = put(&mut game, player, "Firdoch Core", Zone::Graveyard);
    let mut foretold = game.clone();
    let object = foretold.object_ref(card);
    act(&mut foretold, Action::AnnounceForetell { object });
    choose(&mut foretold, |action| {
        matches!(action, Action::PayForetell { .. })
    });
    for _ in 0..2 {
        foretold.begin_step(Step::End);
        pass_pair(&mut foretold);
    }
    foretold.begin_step(Step::Main1);
    foretold.state.players[player.index()].mana = [0, 0, 1, 0, 0, 0];
    let object = foretold.object_ref(card);
    act(
        &mut foretold,
        Action::AnnounceForetold {
            object,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    pay(&mut foretold);

    cast(&mut game, card, None);
    for branch in [&mut game, &mut foretold] {
        pass_pair(branch);
        act(
            branch,
            Action::ChooseCreatureType {
                creature_type: CreatureType::from_name("Bear").unwrap(),
            },
        );
    }
    let select = |game: &Game, card| Action::SelectGraveyardReturn {
        object: game.object_ref(card),
    };
    for invalid in [enemy, nonmember, noncreature] {
        let selection = select(&game, invalid);
        reject(&mut game, selection);
        assert_eq!(foretold.object_view(invalid).zone, Zone::Graveyard);
    }
    let mut declined = game.clone();
    act(&mut declined, Action::FinishGraveyardReturn);
    assert!(
        bears
            .iter()
            .all(|&id| declined.object_view(id).zone == Zone::Graveyard)
    );
    for card in &bears[..2] {
        let selection = select(&game, *card);
        act(&mut game, selection);
    }
    for (i, card) in bears.into_iter().enumerate() {
        assert_eq!(
            game.object_view(card).zone,
            if i == 2 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(foretold.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn mandatory_graveyard_exile_is_all_or_nothing_and_failure_draws_after_the_source_left() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &UPKEEP_EXILE)]);
    let player = Player::P0;
    for enough in [false, true] {
        let mut game = scenario(player.other());
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let accessible = put(&mut game, player, "Opt", Zone::Graveyard);
        let other = put(
            &mut game,
            player,
            "Forest",
            if enough { Zone::Graveyard } else { Zone::Hand },
        );
        let foreign = put(&mut game, player.other(), "Opt", Zone::Graveyard);
        game.begin_step(Step::End);
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::Upkeep);
        assert!(game.move_object(source, Zone::Exile).moved);
        pass_pair(&mut game);
        if enough {
            let select = |game: &Game, card| Action::Sacrifice {
                object: game.object_ref(card),
            };
            let invalid = select(&game, foreign);
            reject(&mut game, invalid);
            reject(&mut game, Action::DeclineEffectPayment);
            for card in [accessible, other] {
                let selection = select(&game, card);
                act(&mut game, selection);
            }
            assert_eq!(game.object_view(accessible).zone, Zone::Exile);
            assert_eq!(game.object_view(other).zone, Zone::Exile);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        } else {
            assert_eq!(game.object_view(accessible).zone, Zone::Graveyard);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        }
    }
}

#[test]
fn graveyard_upkeep_requires_a_live_giant_only_when_it_triggers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GIANT_UPKEEP)]);
    for player in [Player::P0, Player::P1] {
        let mut root = scenario(player);
        let front = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
        let grave = put(&mut root, player, "Grizzly Bears", Zone::Graveyard);
        put(&mut root, player.other(), "Grizzly Bears", Zone::Graveyard);
        put(&mut root, player.other(), "Hill Giant", Zone::Battlefield);
        put(&mut root, player, "Grizzly Bears", Zone::Hand);
        let mut with_giant = root.clone();
        let giant = put(&mut with_giant, player, "Hill Giant", Zone::Battlefield);
        for (branch, expected) in [(&mut root, 1), (&mut with_giant, 2)] {
            branch.begin_step(Step::Upkeep);
            branch.give_priority();
            branch.prepare_triggers();
            while matches!(branch.state.pending, Pending::OrderTriggers { .. }) {
                choose(branch, |action| matches!(action, Action::PutTrigger { .. }));
            }
            assert_eq!(branch.state.stack.len(), expected);
            assert!(
                branch
                    .state
                    .stack
                    .iter()
                    .any(|item| item.source.unwrap().id == front)
            );
            if expected == 2 {
                assert!(
                    branch
                        .state
                        .stack
                        .iter()
                        .any(|item| item.source.unwrap().id == grave)
                );
                assert!(branch.move_object(giant, Zone::Exile).moved);
                assert!(branch.move_object(grave, Zone::Exile).moved);
            }
            settle(branch);
            assert_eq!(
                branch.observe(player).players[player.other().index()].life,
                20 - 2 * expected as i128
            );
        }
    }
}

#[test]
fn a_graveyard_shuffle_requires_the_complete_per_owner_cohort_and_skips_empty_graveyards() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &SHUFFLE_EACH_GRAVEYARD)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let own = ["Forest", "Grizzly Bears", "Opt", "Hill Giant"]
        .map(|name| put(&mut game, player, name, Zone::Graveyard));
    let other = ["Forest", "Opt"].map(|name| put(&mut game, player.other(), name, Zone::Graveyard));
    let foreign = put(&mut game, player, "Opt", Zone::Exile);
    let mut empty = game.clone();
    for card in other {
        empty.move_object(card, Zone::Exile);
    }
    let unshuffled = empty.state.players[player.other().index()].library.clone();
    for branch in [&mut game, &mut empty] {
        cast(branch, spell, None);
        pass_pair(branch);
        assert_eq!(branch.actor(), Some(player));
        reject(branch, Action::DeclineEffectPayment);
        let choose = |game: &Game, card| Action::ChooseEffectObject {
            object: game.object_ref(card),
        };
        let invalid = choose(branch, foreign);
        reject(branch, invalid);
        for card in own[..3].iter().copied() {
            let action = choose(branch, card);
            act(branch, action);
        }
    }
    // One index for the three earlier choices. The actor has met their
    // quota, so only the other player's two cards can still be selected.
    Game::take_membership_work();
    let choices = game.legal_actions();
    let work = Game::take_membership_work();
    let remaining = other.map(|id| Action::ChooseEffectObject {
        object: game.object_ref(id),
    });
    assert_eq!(&choices[1..], remaining.as_slice());
    assert_eq!(work.0, 3);
    assert!(work.1 >= other.len() && work.1 <= game.state.objects.len());
    assert_eq!(game.observe(player).actions, choices);
    let invalid = Action::ChooseEffectObject {
        object: game.object_ref(own[3]),
    };
    reject(&mut game, invalid);
    assert!(
        own.iter()
            .all(|&card| game.object_view(card).zone == Zone::Graveyard)
    );
    for card in other {
        let action = Action::ChooseEffectObject {
            object: game.object_ref(card),
        };
        act(&mut game, action);
    }
    assert!(
        own[..3]
            .iter()
            .all(|&card| game.state.players[player.index()].library.contains(&card))
    );
    assert!(other.iter().all(|&card| {
        game.state.players[player.other().index()]
            .library
            .contains(&card)
    }));
    assert_eq!(game.object_view(own[3]).zone, Zone::Graveyard);
    assert_eq!(
        empty.state.players[player.other().index()].library,
        unshuffled
    );
}
