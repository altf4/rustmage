use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleControlledSubtypeDamage("Giant");
const BEARER: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DEAL: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: one(TargetRule::Any),
    program: &[Instruction::Damage(2)],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const DEALER: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    activated: &[DEAL],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn replay(g: &mut Game, action: Action) {
    let saved = g.snapshot();
    let mut branch = g.clone();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    branch
        .apply_index(g.actor().unwrap(), g.revision(), index)
        .unwrap();
    act(g, action.clone());
    assert_eq!(g.snapshot(), branch.snapshot());
    branch.restore(&saved).unwrap();
    act(&mut branch, action);
    assert_eq!(g.snapshot(), branch.snapshot());
}

#[test]
fn giant_trample_assigns_lethal_before_the_two_recipients_double_independently() {
    let _rules = fixture_rules::activate(&[
        (named("Grizzly Bears"), &BEARER),
        (named("Hill Giant"), &DEALER),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let blocking = g.object_ref(blocker);
        pass_pair(&mut g);
        pass_pair(&mut g);
        act(&mut g, Action::Attack { card: giant });
        act(&mut g, Action::FinishAttackers);
        pass_pair(&mut g);
        act(
            &mut g,
            Action::Block {
                blocker,
                attacker: giant,
            },
        );
        act(&mut g, Action::FinishBlockers);
        pass_pair(&mut g);
        let range = g.damage_assignment_range().unwrap();
        assert_eq!(
            (range.target, range.minimum, range.maximum),
            (Target::Card(blocker), 2, 5)
        );
        reject(
            &mut g,
            Action::AssignDamage {
                target: range.target,
                amount: 1,
            },
        );
        replay(
            &mut g,
            Action::AssignDamage {
                target: range.target,
                amount: 2,
            },
        );
        assert_eq!(g.state.players[p.other().index()].life, 14);
        assert_eq!(g.object_view(giant).damage, 2);
        assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
        assert!(
            g.observe(p)
                .permanent_damage_history
                .iter()
                .any(|row| row.recipient == blocking
                    && row.source == g.object_ref(giant)
                    && row.amount == 4)
        );
    }
}

#[test]
fn a_departed_giant_uses_its_last_controller_while_ordinary_spells_and_other_giants_keep_their_damage()
 {
    let _rules = fixture_rules::activate(&[
        (named("Grizzly Bears"), &BEARER),
        (named("Hill Giant"), &DEALER),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let target = Target::Player(p.other());
        g.change_controller(g.object_ref(giant), p);
        choose(
            &mut g,
            |a| matches!(a, Action::Activate { card, ability: 0, target: Some(t), .. } if *card == giant && *t == target),
        );
        act(&mut g, Action::Pass);
        let bounce = put(&mut g, p.other(), "Unsummon", Zone::Hand);
        cast(&mut g, bounce, Some(Target::Card(giant)));
        settle(&mut g);
        assert_eq!(g.object_view(giant).zone, Zone::Hand);
        assert_eq!(g.state.players[p.other().index()].life, 16);
        let shock = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(target));
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 14);
        let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        act(&mut g, Action::Pass);
        choose(
            &mut g,
            |a| matches!(a, Action::Activate { card, ability: 0, target: Some(Target::Player(v)), .. } if *card == enemy && *v == p),
        );
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 18);
    }
}
