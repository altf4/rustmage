pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Put target creature on top of its owner's library.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
        },
        SpellMode {
            text: "Jeskai Charm deals 4 damage to target opponent or planeswalker.",
            targets: one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::PLANESWALKER,
            ])),
            program: &[Instruction::damage(4)],
        },
        SpellMode::untargeted(
            "Creatures you control get +1/+1 and gain lifelink until end of turn.",
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::LIFELINK,
                },
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
