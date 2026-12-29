pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Wall"),
            }),
            &[Instruction::prevent_blocking(Subject::Targets)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(3)),
            one(TargetRule::CREATURE),
            &[Instruction::PreventNextControllerUntap(Subject::Targets)],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(generic(4)),
                &[Instruction::VentureIntoDungeon(&[
                    Card::from_catalogue_id(8693),
                    Card::from_catalogue_id(8694),
                    Card::from_catalogue_id(8695),
                ])],
            )
        },
    ],
    ..CardRules::EMPTY
};
