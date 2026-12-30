pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::WHITE),
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(1),
            }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::BLUE),
            one(TargetRule::CREATURE),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
