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
