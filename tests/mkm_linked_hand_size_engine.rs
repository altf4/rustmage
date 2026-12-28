//! A resolution-created hand-size setter follows continuous control of its exact source.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LINKED_SETTER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::NoMaximumHandSizeWhileSourceControlled,
        ],
    }],
    ..CardRules::EMPTY
};

const FINITE_SETTER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaximumHandSize(4)],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn begin_end(game: &mut Game) {
    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
}

fn blink(game: &mut Game, id: CardId) {
    game.move_object(id, Zone::Exile);
    game.move_object(id, Zone::Battlefield);
}

#[test]
fn grant_checks_exact_current_control_at_resolution_after_the_independent_draw() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Bear Cub").unwrap(), &LINKED_SETTER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let id = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let source = game.object_ref(id);
    begin_end(&mut game);

    let mut stolen = game.clone();
    stolen.change_controller(source, opponent);
    pass_pair(&mut stolen);
    assert_eq!(stolen.hand_count(player), 1);
    assert_eq!(stolen.maximum_hand_size(player), Some(7));
    assert_eq!(stolen.maximum_hand_size(opponent), Some(7));

    let mut regained_before_resolution = game.clone();
    regained_before_resolution.change_controller(source, opponent);
    regained_before_resolution.change_controller(source, player);
    pass_pair(&mut regained_before_resolution);
    assert_eq!(regained_before_resolution.maximum_hand_size(player), None);

    let mut gone = game.clone();
    blink(&mut gone, id);
    assert_ne!(gone.object_ref(id), source);
    pass_pair(&mut gone);
    assert_eq!(gone.hand_count(player), 1);
    assert_eq!(gone.maximum_hand_size(player), Some(7));

    let mut phased = game.clone();
    phased.phase_out_batch(&[id]);
    pass_pair(&mut phased);
    phased.phase_in_for_untap(player);
    assert_eq!(phased.object_ref(id), source);
    assert_eq!(phased.hand_count(player), 1);
    assert_eq!(phased.maximum_hand_size(player), Some(7));

    act(&mut game, Action::Pass);
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(opponent, game.revision(), index)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let timeline = game.observe(player).hand_size_timeline.unwrap();
    assert_eq!(timeline.maximum, [None, Some(7)]);
    assert_eq!(timeline.linked.len(), 1);
    assert_eq!(
        (timeline.linked[0].source, timeline.linked[0].player),
        (source, player)
    );
    assert!(game.observe(player).players[player.index()].no_maximum_hand_size);
}

#[test]
fn loss_and_phasing_end_the_link_without_renewal_and_cleanup_uses_the_latest_setter() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &LINKED_SETTER),
        (Card::from_name("Short Bow").unwrap(), &FINITE_SETTER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let id = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let source = game.object_ref(id);
    let old_limit = put(&mut game, player, "Short Bow", Zone::Battlefield);
    assert_eq!(game.maximum_hand_size(player), Some(4));
    for _ in 0..7 {
        put(&mut game, player, "Forest", Zone::Hand);
    }
    begin_end(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.hand_count(player), 8);
    assert_eq!(game.maximum_hand_size(player), None);
    game.move_object(old_limit, Zone::Graveyard);

    let mut uncontrolled = game.clone();
    uncontrolled.change_controller(source, opponent);
    uncontrolled.change_controller(source, player);
    assert_eq!(uncontrolled.maximum_hand_size(player), Some(7));
    assert!(
        uncontrolled
            .observe(player)
            .hand_size_timeline
            .unwrap()
            .linked
            .is_empty()
    );

    let mut blinked = game.clone();
    blink(&mut blinked, id);
    assert_ne!(blinked.object_ref(id), source);
    assert_eq!(blinked.maximum_hand_size(player), Some(7));

    let mut phased = game.clone();
    phased.phase_out_batch(&[id]);
    assert_eq!(phased.maximum_hand_size(player), Some(7));
    phased.phase_in_for_untap(player);
    assert_eq!(phased.object_ref(id), source);
    assert_eq!(phased.maximum_hand_size(player), Some(7));

    let mut copied = game.clone();
    copied.apply_temporary_copy(
        source,
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    assert_eq!(copied.maximum_hand_size(player), None);

    let later_limit = put(&mut game, player, "Short Bow", Zone::Battlefield);
    assert_eq!(game.maximum_hand_size(player), Some(4));
    let overridden = game.clone();
    game.move_object(later_limit, Zone::Graveyard);
    assert_eq!(game.maximum_hand_size(player), None);
    pass_pair(&mut game);
    assert_eq!(game.state.active, opponent);
    assert_eq!(game.hand_count(player), 8);

    for (mut branch, remaining) in [
        (uncontrolled, 7),
        (blinked, 7),
        (phased, 7),
        (overridden, 4),
    ] {
        pass_pair(&mut branch);
        assert_eq!(branch.state.step, Step::Cleanup);
        for _ in remaining..8 {
            choose(&mut branch, |action| {
                matches!(action, Action::Discard { .. })
            });
        }
        assert_eq!(branch.hand_count(player), remaining);
    }
}

#[test]
fn continuous_hand_size_changes_follow_controller_and_newer_setters() {
    const LOWER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AdjustMaximumHandSize {
                opponent: true,
                amount: -2,
            }],
        }],
        ..CardRules::EMPTY
    };
    const HIGHER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AdjustMaximumHandSize {
                opponent: false,
                amount: 1,
            }],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &LOWER),
        (Card::GrizzlyBears, &HIGHER),
        (Card::from_name("Short Bow").unwrap(), &FINITE_SETTER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    assert_eq!(g.maximum_hand_size(p), Some(5));
    let fixed = put(&mut g, p, "Short Bow", Zone::Battlefield);
    assert_eq!(g.maximum_hand_size(p), Some(4));
    let bonus = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(g.maximum_hand_size(p), Some(5));
    g.move_object(fixed, Zone::Graveyard);
    assert_eq!(g.maximum_hand_size(p), Some(6));
    g.change_controller(g.object_ref(enemy), p);
    assert_eq!(g.maximum_hand_size(p), Some(8));
    assert_eq!(g.maximum_hand_size(p.other()), Some(5));
    g.phase_out_batch(&[bonus]);
    assert_eq!(g.maximum_hand_size(p), Some(7));
    g.phase_in_for_untap(p);
    g.grant_no_maximum_hand_size(p);
    blink(&mut g, bonus);
    assert_eq!(g.maximum_hand_size(p), None);
    assert!(
        g.hand_size_timeline()
            .unwrap()
            .sources
            .iter()
            .any(|row| row.adjustment == Some(1) && row.source == g.object_ref(bonus))
    );
}
