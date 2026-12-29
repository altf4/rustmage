// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            },
            Instruction::AddCharacteristics {
                subject: Subject::Targets,
                addition: CharacteristicAddition {
                    card_types: CREATURE_KIND | ENCHANTMENT_KIND,
                    creature_types: &["Horror"],
                    colors: 0,
                    duration: AnimationDuration::EndOfTurn,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
