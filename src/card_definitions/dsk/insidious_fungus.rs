pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::modal(&[
            SpellMode {
                text: "Destroy target artifact.",
                targets: one(TargetRule::ARTIFACT),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Destroy target enchantment.",
                targets: one(TargetRule::ENCHANTMENT),
                program: &[Instruction::DESTROY],
            },
            SpellMode::untargeted(
                "Draw a card. Then you may put a land card from your hand onto the battlefield tapped.",
                &[
                    Instruction::draw(1),
                    Instruction::MayPutHandLand {
                        tapped: true,
                        skip: 0,
                    },
                ],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
