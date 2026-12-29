pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::DEFENDER,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(4)),
            &[Instruction::RemoveKeywords {
                subject: Subject::Source,
                keywords: Keywords::DEFENDER,
            }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::PERMANENT),
            &[Instruction::Untap(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
