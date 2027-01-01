use super::*;

const EXCHANGE: CardRules = CardRules {
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[
            Instruction::may_if(OptionalCondition::SourceCanExchangeWithCastSpell, 1),
            Instruction::ExchangeControlWithCastSpell,
        ],
    )],
    ..opener(3, 3)
};

pub(super) fn exercise(audit: &mut Audit) {
    attack_return(audit);
    let mut t = Deal::new(&["Shock"])
        .other(&["Grizzly Bears"])
        .rules("Grizzly Bears", &EXCHANGE)
        .start(audit);
    t.cast("Shock", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::EffectOptional);
    t.act(Action::ChooseOptional { accept: true });
    assert_eq!(t.kind(), K::Retarget);
    assert_eq!(t.game().actor(), Some(P1));
    t.act(Action::SetStackTarget {
        index: 0,
        target: Target::Player(P0),
    });
    t.act(Action::FinishStackTargets);
    assert_eq!(t.game().observe(P0).stack[0].controller, P1);
    t.pass();
    assert_eq!(t.game().state.players[P0.index()].life, 18);
    assert_eq!(t.game().object_view(t.id("Grizzly Bears")).controller, P0);
}

fn attack_return(audit: &mut Audit) {
    const ATTACKER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttackReturnControlledEnchantment],
        }],
        ..opener(4, 4)
    };
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub"])
        .rules("Grizzly Bears", &ATTACKER)
        .rules("Bear Cub", &ATTACKER)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    let card = t.id("Grizzly Bears");
    t.act(Action::Attack { card });
    t.reject(Action::Attack {
        card: t.id("Bear Cub"),
    });
    let source = t.id(STARTER);
    let object = t.game().object_ref(source);
    t.act(Action::FinishAttackers);
    assert_eq!(t.kind(), K::AttackPayment);
    t.reject(Action::ChooseAttackReturn {
        object: t.game().object_ref(card),
    });
    t.act(Action::AbortAttackPayment);
    assert!(!t.game().object_view(card).tapped);
    t.act(Action::FinishAttackers);
    t.act(Action::ChooseAttackReturn { object });
    assert_eq!(t.game().object_view(source).zone, Zone::Hand);
    t.until(K::Blockers);
}
