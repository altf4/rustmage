pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::TAP_BLUE],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCastUsingSourceMana(CastFilter::Permanent),
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOURS
            }),
        ),
        program: &[Instruction::CopyTargetsFromCastSpell],
    }],
    ..CardRules::EMPTY
};
