// Pinned Oracle and complete XMage class: hand discard cost and targeted end step.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::discard_from(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, -4, -4)],
        )
    }],
    ..CardRules::EMPTY
};
