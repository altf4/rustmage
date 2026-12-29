pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::PERMANENT),
        program: &[Instruction::Untap(Subject::Targets)],
    }],
    activated: &[
        ActivatedAbility::cycling(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::ANY
            })),
            &[Instruction::Untap(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
