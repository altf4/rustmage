pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create a 2/2 black Zombie creature token.",
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5258),
                amount: 1,
                tapped: false,
            }],
        },
        SpellMode {
            text: "Destroy target nonartifact, nonblack creature. It can't be regenerated.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Creature,
                    predicate: &TargetPredicate::WithoutColors(4),
                },
                predicate: &TargetPredicate::WithoutKinds(16),
            }),
            program: &[Instruction::DestroyWithoutRegeneration],
        },
    ]),
    ..CardRules::EMPTY
};
