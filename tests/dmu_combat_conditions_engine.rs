use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::{cards::*, engine::*};

use crate::support::*;

const SOLDIER: Card = Card::from_catalogue_id(6973);
const RECRUIT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::ControlsCreatureWithPowerAboveBase,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(SOLDIER, 1)],
    }],
    ..CardRules::EMPTY
};

const OTHERS_ATTACKING: CreatureFilter = CreatureFilter {
    attacking: true,
    ..CreatureFilter::OTHER_YOURS
};
const RALLY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow_group(BattlefieldGroup::Creatures(&[OTHERS_ATTACKING]), 1, 1),
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::Creatures(&[OTHERS_ATTACKING]),
                predicates: &[TargetPredicate::Colors(1 << ChoiceColor::Red.index())],
                effect: BattlefieldGroupEffect::Grant(Keywords::TRAMPLE),
            },
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::Creatures(&[OTHERS_ATTACKING]),
                predicates: &[TargetPredicate::Colors(1 << ChoiceColor::White.index())],
                effect: BattlefieldGroupEffect::UNTAP,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const WHITE: u8 = 1 << ChoiceColor::White as usize;
const RED: u8 = 1 << ChoiceColor::Red as usize;
const GREEN: u8 = 1 << ChoiceColor::Green as usize;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn begin_end_step(game: &mut Game, player: Player) {
    game.state.active = player;
    game.state.priority = player;
    game.state.step = Step::Main2;
    passes(game);
    assert_eq!(game.state.step, Step::End);
}

fn soldiers(game: &Game, player: Player) -> usize {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == SOLDIER)
        .count()
}

#[test]
fn intervening_if_compares_live_power_to_the_current_setter_and_cda_at_both_times() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RECRUIT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        let swamp = put(&mut game, player, "Swamp", Zone::Battlefield);
        let cda = put(&mut game, player, "Crusader of Odric", Zone::Battlefield);
        let animated = put(&mut game, player, "Short Bow", Zone::Battlefield);
        game.change_object_form(
            game.object_ref(animated),
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: Some((4, 4)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            },
            AnimationTypeMode::AddCreature,
        );
        assert_eq!(stats(&game, cda), (3, 3));
        assert_eq!(stats(&game, animated), (4, 4));
        let noncreature = put(&mut game, player, "Short Bow", Zone::Battlefield);
        game.add_counter(noncreature, CounterKind::PlusOne, 1);
        let opposing = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.add_counter(opposing, CounterKind::PlusOne, 1);

        let mut no_boost = game.clone();
        begin_end_step(&mut no_boost, player);
        assert!(no_boost.state.stack.is_empty());
        assert_eq!(soldiers(&no_boost, player), 0);

        game.add_counter(animated, CounterKind::PlusOne, 1);
        let mut wrong_turn = game.clone();
        begin_end_step(&mut wrong_turn, player.other());
        assert!(wrong_turn.state.stack.is_empty());

        begin_end_step(&mut game, player);
        assert_eq!(game.state.stack.len(), 1);
        let pending = game.snapshot();
        for different_creature_qualifies in [false, true] {
            game.restore(&pending).unwrap();
            if different_creature_qualifies {
                game.add_counter(cda, CounterKind::PlusOne, 1);
            }
            let shrink = put(&mut game, player, "Disfigure", Zone::Hand);
            act(&mut game, Action::TapMana { card: swamp });
            cast(&mut game, shrink, Some(Target::Card(animated)));
            settle(&mut game);
            assert_eq!(stats(&game, animated), (3, 3));
            assert_eq!(
                soldiers(&game, player),
                usize::from(different_creature_qualifies)
            );
        }

        game.restore(&pending).unwrap();
        game.move_object(source, Zone::Exile);
        settle(&mut game);
        assert_eq!(soldiers(&game, player), 1);
    }
}

#[test]
fn attack_trigger_uses_live_attackers_and_colors_then_keeps_its_exact_grants() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RALLY)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let red = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let white = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let both = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let green = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let removed = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let bench = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.set_color_effects(&[source, bench], RED | WHITE, AnimationDuration::Permanent);
    game.tap_objects(&[bench]);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [source, red, white, both, green, removed] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());
    assert!(!game.object_view(source).tapped);

    for (id, colors) in [
        (red, RED),
        (white, WHITE),
        (both, RED | WHITE),
        (removed, RED | WHITE),
    ] {
        game.set_color_effects(&[id], colors, AnimationDuration::Permanent);
    }
    game.tap_objects(&[source]);
    game.add_counter(white, CounterKind::Stun, 1);
    game.remove_from_combat(removed, game.object_ref(removed));

    let before_joined = game.state.objects.len() as CardId;
    game.stage_attacking_token_recipe(player, CopyRecipe::new(Card::GrizzlyBears));
    assert!(!game.advance_replacements(false));
    let joined = before_joined;
    game.set_color_effects(&[joined], WHITE, AnimationDuration::Permanent);
    assert!(game.object_view(joined).attacking);
    let ready = game.snapshot();
    let mut branch = game.clone();
    settle(&mut branch);
    settle(&mut game);
    assert_eq!(game.snapshot(), branch.snapshot());
    branch.restore(&ready).unwrap();
    assert_eq!(branch.snapshot(), ready);

    for id in [red, white, both, green, joined] {
        assert_eq!(stats(&game, id), (3, 3));
        assert!(game.object_view(id).attacking);
    }
    for id in [red, both] {
        assert!(game.keywords(id).contains(Keywords::TRAMPLE));
    }
    for id in [white, green, removed, bench, joined] {
        assert!(!game.keywords(id).contains(Keywords::TRAMPLE));
    }
    assert!(game.object_view(red).tapped && game.object_view(white).tapped);
    assert!(!game.object_view(both).tapped && !game.object_view(joined).tapped);
    assert_eq!(game.counter_count(white, CounterKind::Stun), 0);
    assert!(game.object_view(source).tapped && game.object_view(bench).tapped);
    assert_eq!(stats(&game, source), (3, 3));
    assert_eq!(stats(&game, bench), (2, 2));
    assert_eq!(stats(&game, removed), (2, 2));

    game.set_color_effects(&[both], GREEN, AnimationDuration::Permanent);
    game.change_controller(game.object_ref(both), player.other());
    assert!(!game.object_view(both).attacking);
    assert_eq!(stats(&game, both), (3, 3));
    assert!(game.keywords(both).contains(Keywords::TRAMPLE));

    let old = game.object_ref(red);
    game.move_object(red, Zone::Exile);
    game.move_object(red, Zone::Battlefield);
    assert_ne!(game.object_ref(red), old);
    assert_eq!(stats(&game, red), (2, 2));
    assert!(!game.keywords(red).contains(Keywords::TRAMPLE));
}

#[test]
fn each_tap_group_uses_effective_color_and_the_targeted_players_current_lands() {
    const TAP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            &[
                Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 2,
                    },
                    predicates: &[],
                    effect: BattlefieldGroupEffect::Tap,
                },
                Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::Creatures(&[CreatureFilter {
                        relation: -1,
                        other: false,
                        attacking: false,
                        ..OTHERS_ATTACKING
                    }]),
                    predicates: &[TargetPredicate::WithoutColors(
                        1 << ChoiceColor::White.index(),
                    )],
                    effect: BattlefieldGroupEffect::Tap,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &TAP)]);
    let p = Player::P0;
    for target in [p, p.other()] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Opt", Zone::Hand);
        let first = put(&mut g, p, "Island", Zone::Battlefield);
        let second = put(&mut g, p.other(), "Forest", Zone::Battlefield);
        let white = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let green = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let colorless = put(&mut g, p.other(), "Gingerbrute", Zone::Battlefield);
        cast(&mut g, spell, Some(Target::Player(target)));
        g.set_color_effects(&[white], WHITE | RED, AnimationDuration::Permanent);
        let late = put(&mut g, target, "Swamp", Zone::Battlefield);
        settle(&mut g);
        assert_eq!(g.object_view(first).tapped, target == p);
        assert_eq!(g.object_view(second).tapped, target != p);
        assert!(g.object_view(late).tapped);
        assert!(g.object_view(green).tapped && g.object_view(colorless).tapped);
        assert!(!g.object_view(white).tapped);
    }
}
