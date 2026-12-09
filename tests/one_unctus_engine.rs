//! Layered tap grants and exact source-relative artifact animation.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const BLUE: u8 = 2;
const LOOT: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Granted(&TriggerCondition::SelfBecomesTapped),
    targets: TargetPlan::NONE,
    program: &[
        Instruction::Draw(PlayerSet::Controller, 1),
        Instruction::Discard(PlayerSet::Controller, 1),
    ],
};
const UNC: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[LOOT],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::OtherControlledColoredCreatureTapTrigger {
                    colors: BLUE,
                    ability: 0,
                },
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    relation: 0,
                    other: true,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: true,
                }],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            }],
        },
    ],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Blue),
            Instruction::AddCharacteristics {
                subject: Subject::Targets,
                addition: CharacteristicAddition {
                    card_types: 16,
                    creature_types: &[],
                    colors: BLUE,
                    duration: AnimationDuration::EndOfTurn,
                },
            },
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const RETROFITTER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 16,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        program: &[Instruction::AnimateTargetsWhileSourceRemains {
            artifact: true,
            base: (4, 4),
        }],
    }],
    ..CardRules::EMPTY
};
const TAP: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Tap]),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn choose_card(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate_recolor(
    game: &mut Game,
    player: Player,
    source: CardId,
    target: CardId,
    route: ActivationCostRoute,
) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for _ in 0..5 {
        if game.state.announcing.is_none() {
            return;
        }
        let target = choose_card(target);
        if game.legal_actions().contains(&target) {
            act(game, target);
        } else if let Some(choice) = game
            .observe(player)
            .cost_choices
            .iter()
            .find(|choice| choice.activation_route == Some(route))
        {
            act(game, Action::ChooseActivationCost { cost: choice.index });
        } else {
            pay(game);
        }
    }
    panic!("Unctus recolor exceeded its announcement budget");
}

#[test]
fn recoloring_adds_the_tap_trigger_and_artifact_bonus_and_payments_remain_distinct() {
    let unctus = named("Mockingbird");
    let tap = named("Unsummon");
    let _rules = fixture_rules::activate(&[(unctus, &UNC), (tap, &TAP)]);
    let player = Player::P0;
    let mut initial = scenario(player);
    let source = spawn(&mut initial, player, unctus, Zone::Battlefield);
    let bear = put(&mut initial, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(
        &mut initial,
        player.other(),
        "Azure Beastbinder",
        Zone::Battlefield,
    );
    initial.tap_objects(&[source, bear, enemy]);
    assert!(initial.state.pending_triggers.is_empty());
    initial.state.objects[bear as usize].tapped = false;

    for (route, life) in [
        (ActivationCostRoute::Printed, 20),
        (ActivationCostRoute::PhyrexianLife, 18),
    ] {
        let mut game = initial.clone();
        let mana = game.state.players[player.index()].mana[1];
        activate_recolor(&mut game, player, source, bear, route);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, life);
        assert_eq!(
            game.state.players[player.index()].mana[1],
            mana - u32::from(life == 20)
        );
        let recolored = game.object_view(bear);
        assert_eq!(recolored.kinds & 17, 17);
        assert_eq!(recolored.colors, BLUE | 16);
        assert_eq!((recolored.power, recolored.toughness), (3, 3));
        let mut expiry = game.clone();
        expiry.expire_animations();
        assert_eq!(expiry.object_view(bear).kinds & 16, 0);
        assert_eq!(expiry.object_view(bear).colors, 16);
        expiry.tap_objects(&[bear]);
        assert!(expiry.state.pending_triggers.is_empty());

        let spell = spawn(&mut game, player, tap, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(bear)));
        passes(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.source.unwrap().object, game.object_ref(bear));
        assert_eq!(trigger.controller, player);
        assert_eq!(
            trigger.attachment_trigger.as_ref().unwrap().grantor,
            game.object_ref(source)
        );
        game.tap_objects(&[bear]);
        assert!(game.state.pending_triggers.is_empty());
        game.move_object(source, Zone::Graveyard);
        passes(&mut game);
        assert_eq!(game.hand_count(player), 1);
        choose(&mut game, |action| matches!(action, Action::Discard { .. }));
        settle(&mut game);
        assert_eq!(game.hand_count(player), 0);
    }
}

#[test]
fn tap_grant_uses_current_control_and_respects_ability_removal_on_either_side() {
    let unctus = named("Mockingbird");
    let _rules = fixture_rules::activate(&[(unctus, &UNC)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let blue = put(&mut game, opponent, "Azure Beastbinder", Zone::Battlefield);
    let source = spawn(&mut game, player, unctus, Zone::Battlefield);
    let both = game.object_ref(blue);
    let provider = game.object_ref(source);

    let mut hostile = game.clone();
    hostile.tap_objects(&[blue]);
    assert!(hostile.state.pending_triggers.is_empty());
    game.record_control(both, player, None);
    let mut blanked = game.clone();
    blanked.remove_abilities_exact(&[both], provider, player, AnimationDuration::Permanent);
    blanked.tap_objects(&[blue]);
    assert!(blanked.state.pending_triggers.is_empty());
    let mut provider_blanked = game.clone();
    provider_blanked.remove_abilities_exact(
        &[provider],
        both,
        player,
        AnimationDuration::Permanent,
    );
    provider_blanked.tap_objects(&[blue]);
    assert!(provider_blanked.state.pending_triggers.is_empty());

    game.tap_objects(&[blue]);
    assert_eq!(game.state.pending_triggers.len(), 1);
    assert_eq!(game.state.pending_triggers[0].controller, player);
    assert_eq!(game.state.pending_triggers[0].source.unwrap().object, both);
}

#[test]
fn artifact_form_keeps_types_and_counters_and_depends_on_exact_source_presence() {
    let definition = named("Azure Beastbinder");
    let _rules = fixture_rules::activate(&[(definition, &RETROFITTER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let artifact = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let other = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let source = spawn(&mut game, player, definition, Zone::Hand);
    game.add_counter(artifact, CounterKind::PlusOne, 1);
    let original = game.object_ref(artifact);
    cast(&mut game, source, None);
    passes(&mut game);
    reject(&mut game, choose_card(other));
    let choose = choose_card(artifact);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, choose);
    assert_eq!(indexed.snapshot(), game.snapshot());
    let checkpoint = game.snapshot();

    let mut departed = game.clone();
    departed.move_object(source, Zone::Graveyard);
    departed.move_object(source, Zone::Battlefield);
    // Decline the new source's trigger while the older trigger still waits.
    departed.prepare_triggers();
    act(&mut departed, Action::FinishTargets);
    settle(&mut departed);
    assert_eq!(departed.object_view(artifact).kinds & 1, 0);

    settle(&mut game);
    let animated = game.object_view(artifact);
    assert_eq!(animated.kinds & 17, 17);
    assert!(game.has_subtype(artifact, "Food"));
    assert_eq!(game.object_ref(artifact), original);
    assert_eq!((animated.power, animated.toughness), (5, 5));
    let exact_source = game.object_ref(source);
    game.remove_abilities_exact(
        &[exact_source],
        original,
        player,
        AnimationDuration::Permanent,
    );
    game.record_control(exact_source, player.other(), None);
    assert_eq!(game.object_view(artifact).power, 5);
    game.phase_out_batch(&[artifact]);
    game.phase_in_for_untap(player);
    assert_eq!(game.object_view(artifact).power, 5);

    game.phase_out_batch(&[source]);
    assert_eq!(game.object_view(artifact).kinds & 1, 0);
    game.phase_in_for_untap(player.other());
    assert_eq!(game.object_ref(source), exact_source);
    assert_eq!(game.object_view(artifact).kinds & 1, 0);

    game.restore(&checkpoint).unwrap();
    settle(&mut game);
    assert_eq!(game.object_view(artifact).power, 5);
    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.object_view(artifact).kinds & 1, 0);
    assert_eq!(game.counter_count(artifact, CounterKind::PlusOne), 1);
}
