// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::OTHER_CREATURE),
            &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::SourcePower,
                power: 1,
                toughness: 1,
            }],
        )
    }],
    ..CardRules::EMPTY
};
