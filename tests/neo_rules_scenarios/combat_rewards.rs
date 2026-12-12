use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DEPLOY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutHandFilteredUpTo {
            filter: SearchFilter::Artifact,
            maximum: AmountValue::DamageEventAmount,
        }],
    }],
    ..CardRules::EMPTY
};
const COHORT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeCombatDamagePlayerCohort(&["Ninja", "Rogue"]),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn declare(g: &mut Game, attackers: impl IntoIterator<Item = Action>) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for attacker in attackers {
        act(g, attacker);
    }
    act(g, Action::FinishAttackers);
    pass_pair(g);
    act(g, Action::FinishBlockers);
    pass_pair(g);
}

#[test]
fn damage_event_bounds_optional_private_hand_deployment_even_after_dealer_departure() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DEPLOY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let equal = put(&mut g, p, "Swiftfoot Boots", Zone::Hand);
    let high = put(&mut g, p, "The Endstone", Zone::Hand);
    let wrong = put(&mut g, p, "Bear Cub", Zone::Hand);
    let rival = put(&mut g, p.other(), "Gingerbrute", Zone::Hand);
    declare(&mut g, [Action::Attack { card: source }]);
    assert_eq!(
        g.state.stack.last().unwrap().damage_event.unwrap().amount,
        2
    );
    g.move_object(source, Zone::Graveyard);
    pass_pair(&mut g);
    assert!(g.observe(p.other()).effect_choice.is_none());
    for id in [high, wrong, rival] {
        let object = g.object_ref(id);
        reject(&mut g, Action::PutHandPermanent { object });
    }
    let action = Action::PutHandPermanent {
        object: g.object_ref(equal),
    };
    let saved = g.snapshot();
    let mut indexed = g.clone();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    indexed.apply_index(p, g.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert!(g.on_battlefield(equal));
    assert!(g.state.stack.is_empty());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::DeclineHandEntry);
    assert_eq!(indexed.object_view(equal).zone, Zone::Hand);
}

#[test]
fn controlled_ninja_and_rogue_form_one_player_cohort_and_repeat_on_double_strike() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COHORT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let ninja = spawn(&mut g, p, Card::KaitoNinjaToken, Zone::Battlefield);
    let rogue = put(&mut g, p, "Voda Sea Scavenger", Zone::Battlefield);
    let wrong = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let versus_battle = spawn(&mut g, p, Card::KaitoNinjaToken, Zone::Battlefield);
    let battle = put(&mut g, p, "@fixture/siege-front", Zone::Battlefield);
    g.add_counter(battle, CounterKind::Defense, 8);
    let defender = g.object_ref(battle);
    g.set_battle_protector(defender, p.other());
    g.state.objects[ninja as usize].gained_keywords = Keywords::DOUBLE_STRIKE;
    declare(
        &mut g,
        [
            Action::Attack { card: ninja },
            Action::Attack { card: rogue },
            Action::Attack { card: wrong },
            Action::AttackBattle {
                card: versus_battle,
                defender,
            },
        ],
    );
    assert_eq!(g.state.step, Step::FirstStrikeDamage);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].damage_event.unwrap().amount, 2);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.state.step, Step::CombatDamage);
    assert_eq!(g.state.stack.len(), 1);
    let event = g.state.stack[0].damage_event.unwrap();
    assert_eq!(event.amount, 2 + g.stats(rogue).power as u128);
    assert_eq!(event.player, p.other());
    pass_pair(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
}
