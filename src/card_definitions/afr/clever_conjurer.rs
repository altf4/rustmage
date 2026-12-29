const ANY_PERMANENT: TargetRule = TargetRule::PERMANENT;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Filtered {
                base: &ANY_PERMANENT,
                predicate: &TargetPredicate::WithoutName("Clever Conjurer"),
            }),
            &[Instruction::Untap(Subject::Targets)],
        )
    }],
    ..CardRules::EMPTY
};
