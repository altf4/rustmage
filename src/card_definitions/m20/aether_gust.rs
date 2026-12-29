const RED_OR_GREEN: u8 = 8 | 16;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::SpellCharacteristics {
                colors: RED_OR_GREEN,
                min_mana: 0,
                max_mana: u64::MAX,
            },
            TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Colors(RED_OR_GREEN),
            },
        ])),
        &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
    ),
    ..CardRules::EMPTY
};
