// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create a 2/2 green and white Elf Knight creature token with vigilance.",
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(
                Card::from_catalogue_id(11680),
                1,
            )],
        },
        SpellMode {
            text: "Destroy target artifact or enchantment.",
            targets: one(object(16 | 32)),
            program: &[Instruction::Destroy],
        },
    ]),
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
