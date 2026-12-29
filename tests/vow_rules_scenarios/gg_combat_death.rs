use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::temporary_tokens::TokenCleanup;
use rustmage_core::{cards::*, engine::*};

const RETURNER: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDepartedSourceTransformed],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PACK: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: &["Bear", "Wolf"],
            relation: CastRelation::You,
            subject: DepartureSubject::SelfOrOtherMatching,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn simultaneous_deaths_include_the_unmatched_source_and_the_controllers_other_matching_creatures() {
    let _r = fixture_rules::activate(&[(Card::HillGiant, &PACK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let life = g.state.players[p.index()].life;
    let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wrath, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, life + 2);
}
#[test]
fn a_stolen_dying_card_returns_untapped_and_transformed_only_from_its_exact_graveyard_incarnation()
{
    let card = Card::from_name("Brigid, Clachan's Heart").unwrap();
    let _r = fixture_rules::activate(&[(card, &RETURNER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let id = spawn(&mut g, p.other(), card, Zone::Battlefield);
    g.record_control(g.object_ref(id), p, None);
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(id)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    let mut gone = g.clone();
    gone.move_object(id, Zone::Exile);
    gone.move_object(id, Zone::Graveyard);
    settle(&mut gone);
    assert_eq!(gone.object_view(id).zone, Zone::Graveyard);
    settle(&mut g);
    let returned = g.object_view(id);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.card, card.back_face().unwrap());
    assert_eq!(returned.controller, p.other());
    assert!(!returned.tapped);
}

const COPIES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::CreateTargetCopyTappedAttackingDoubleForSubtypes(&["Bear"])],
    ),
    ..CardRules::EMPTY
};
const TEMPORARY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokensThenCleanup {
            token: Card::from_catalogue_id(5710),
            amount: AmountValue::Fixed(1),
            attacking: true,
            cleanup: TokenCleanup::EndCombatSacrifice,
        }],
    ),
    ..CardRules::EMPTY
};
#[test]
fn attacking_tokens_choose_a_defender_each_with_one_or_two_copies_of_the_resolving_target() {
    let shock = Card::from_name("Shock").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _r = fixture_rules::activate(&[(shock, &COPIES), (opt, &TEMPORARY)]);
    let p = Player::P0;
    for (card, target_name, expected) in [
        (shock, Some("Grizzly Bears"), 2),
        (shock, Some("Hill Giant"), 1),
        (opt, None, 1),
    ] {
        let mut g = scenario(p);
        let siege = put(&mut g, p, "@fixture/siege-front", Zone::Battlefield);
        let battle = g.object_ref(siege);
        g.set_battle_protector(battle, p.other());
        g.add_counter(siege, CounterKind::Defense, 8);
        let target = target_name.map(|name| Target::Card(put(&mut g, p, name, Zone::Battlefield)));
        let spell = spawn(&mut g, p, card, Zone::Hand);
        g.state.step = Step::Attackers;
        cast(&mut g, spell, target);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        for n in 0..expected {
            let defender = if n == 0 {
                CombatDefender::Battle(battle)
            } else {
                CombatDefender::Player(p.other())
            };
            let a = Action::ChooseEntryAttackingDefender { defender };
            let saved = g.snapshot();
            let i = g.legal_actions().iter().position(|x| x == &a).unwrap();
            let mut indexed = g.clone();
            indexed.apply_index(p, indexed.revision(), i).unwrap();
            act(&mut g, a);
            assert_eq!(g.snapshot(), indexed.snapshot());
            indexed.restore(&saved).unwrap();
        }
        settle(&mut g);
        let attackers: Vec<_> = g
            .state
            .attackers
            .iter()
            .filter(|a| g.object_view(a.card).is_token())
            .collect();
        assert_eq!(attackers.len(), expected);
        assert!(attackers.iter().all(|a| g.object_view(a.card).tapped));
        assert!(
            attackers
                .iter()
                .any(|a| a.defender == Some(CombatDefender::Battle(battle)))
        );
        if expected == 2 {
            assert!(
                attackers
                    .iter()
                    .any(|a| a.defender == Some(CombatDefender::Player(p.other())))
            );
        }
        if card == opt {
            let token = attackers[0].card;
            g.state.step = Step::CombatDamage;
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            settle(&mut g);
            assert!(!g.on_battlefield(token));
        }
    }
}
