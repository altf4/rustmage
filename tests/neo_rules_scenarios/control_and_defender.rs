use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const RESET: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::OwnersGainControlOfOwnedPermanents],
    ),
    ..CardRules::EMPTY
};
const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: true,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[Instruction::GrantKeywordsWhileSourceControlled(
            Keywords::INDESTRUCTIBLE,
        )],
    }],
    ..CardRules::EMPTY
};
const DEFENDER: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledModifiedAttackWithoutDefender],
    }],
    ..CardRules::EMPTY
};
fn advance(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..26 {
        if done(g) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. } | Action::Pass));
    }
    panic!("missing choice, {:?}", g.state.pending);
}

#[test]
fn owners_gain_control_in_a_batch_even_if_currently_holding_their_own_permanents() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &RESET)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let lent = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.record_fixed_control_batch([
        (g.object_ref(own), p.other()),
        (g.object_ref(theirs), p),
        (g.object_ref(lent), p.other()),
    ]);
    // The permanent is temporarily back with its owner while an older indefinite theft still exists.
    g.record_control(g.object_ref(lent), p, Some(g.state.turn));
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(own).controller, p);
    assert_eq!(g.object_view(theirs).controller, p.other());
    assert_eq!(g.object_view(lent).controller, p);
    g.state.step = Step::End;
    let turn = g.state.turn;
    advance(&mut g, |g| g.state.turn != turn);
    assert_eq!(g.object_view(lent).controller, p);
    g.record_control(g.object_ref(own), p.other(), None);
    assert_eq!(g.object_view(own).controller, p.other());
}

#[test]
fn losing_and_regaining_a_source_ends_the_keyword_duration_even_before_resolution() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Bear Cub").unwrap(), &PROVIDER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let recipient = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let source = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, source, None);
    let choice = Action::ChooseTarget {
        target: Target::Card(recipient),
    };
    advance(&mut g, |g| g.legal_actions().contains(&choice));
    act(&mut g, choice);
    let mut before = g.clone();
    let reference = g.object_ref(source);
    before.record_control(reference, p.other(), None);
    before.record_control(reference, p, None);
    settle(&mut before);
    assert!(
        !before
            .object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    settle(&mut g);
    assert!(
        g.object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    let checkpoint = g.snapshot();
    g.record_control(reference, p.other(), None);
    g.record_control(reference, p, None);
    assert!(
        !g.object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    g.restore(&checkpoint).unwrap();
    g.move_object(source, Zone::Exile);
    g.move_object(source, Zone::Battlefield);
    assert!(
        !g.object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn defender_remains_present_and_only_modified_controlled_creatures_can_attack() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Gleaming Barrier").unwrap(), &DEFENDER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let wall = put(&mut g, p, "Gleaming Barrier", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Gleaming Barrier", Zone::Battlefield);
    let bow = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    assert!(!g.can_declare_attacker(p, wall));
    assert!(g.attach_equipment(g.object_ref(bow), g.object_ref(wall)));
    assert!(g.can_declare_attacker(p, wall));
    assert!(g.object_view(wall).keywords.contains(Keywords::DEFENDER));
    assert!(!g.can_declare_attacker(p, opposing));
    assert!(g.unattach(g.object_ref(bow)));
    assert!(!g.can_declare_attacker(p, wall));
    g.set_counters(wall, Counters::of(CounterKind::Charge, 1));
    assert!(g.can_declare_attacker(p, wall));
    g.set_counters(wall, Counters::default());
    assert!(!g.can_declare_attacker(p, wall));
}

const THEFT: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::ControlledPermanentsOpponentsOwn,
                    minimum: Some(3),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 3)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn end_step_counts_live_controlled_permanents_owned_by_the_opponent() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &THEFT)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
        let token = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        game.state.objects[token as usize].copy_kind = CopyKind::Token;
        game.set_copy_recipe(
            game.object_ref(token),
            CopyRecipe::new(Card::from_name("Bear Cub").unwrap()),
        );
        let artifact = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
        let lent = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let phased = put(&mut game, opponent, "Forest", Zone::Battlefield);
        game.record_fixed_control_batch([
            (game.object_ref(land), player),
            (game.object_ref(token), player),
            (game.object_ref(lent), opponent),
            (game.object_ref(phased), player),
        ]);
        game.phase_out_batch(&[phased]);
        assert_eq!(game.object_view(phased).zone, Zone::PhasedOut);

        let source = put(&mut game, player, "Hill Giant", Zone::Hand);
        cast(&mut game, source, None);
        let choose_artifact = Action::ChooseTarget {
            target: Target::Card(artifact),
        };
        advance(&mut game, |game| {
            game.legal_actions().contains(&choose_artifact)
        });
        act(&mut game, choose_artifact);
        settle(&mut game);
        assert_eq!(game.object_view(artifact).controller, player);
        game.state.step = Step::Main2;

        let land_ref = game.object_ref(land);
        let mut below_at_start = game.clone();
        below_at_start.record_control(land_ref, opponent, None);
        act(&mut below_at_start, Action::Pass);
        act(&mut below_at_start, Action::Pass);
        assert_eq!(below_at_start.state.step, Step::End);
        assert!(below_at_start.state.stack.is_empty());
        assert!(below_at_start.state.pending_triggers.is_empty());
        below_at_start.record_control(land_ref, player, None);
        assert_eq!(below_at_start.hand_count(player), 0);

        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.step, Step::End);
        assert_eq!(game.state.stack.len(), 1);
        let mut below_at_resolution = game.clone();
        below_at_resolution.record_control(land_ref, opponent, None);
        settle(&mut below_at_resolution);
        assert_eq!(below_at_resolution.hand_count(player), 0);

        game.move_object(source, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.object_view(artifact).controller, player);
        assert_eq!(game.hand_count(player), 3);
        assert_eq!(game.hand_count(opponent), 0);
    }
}
