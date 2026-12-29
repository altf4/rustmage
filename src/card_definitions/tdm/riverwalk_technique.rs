pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "The owner of target nonland permanent puts it on their choice of the top or bottom of their library.",
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
        },
        SpellMode {
            text: "Counter target noncreature spell.",
            targets: one(TargetRule::Spell {
                controller: CastRelation::Any,
                kinds: 0,
                excluded: CREATURE_KIND,
            }),
            program: &[Instruction::Counter],
        },
    ]),
    ..CardRules::EMPTY
};
