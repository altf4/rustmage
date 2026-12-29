const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..TAP
        },
        ActivatedAbility {
            targets: one(TargetRule::Filtered {
                base: &TargetRule::OPPOSING_CREATURE,
                predicate: &TargetPredicate::Attacking,
            }),
            program: &[
                Instruction::Untap(Subject::Targets),
                Instruction::RemoveFromCombat(Subject::Targets),
            ],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
