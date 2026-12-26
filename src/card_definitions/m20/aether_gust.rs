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
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 0,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Colors(RED_OR_GREEN),
            },
        ])),
        &[Instruction::OwnerLibrary],
    ),
    ..CardRules::EMPTY
};
