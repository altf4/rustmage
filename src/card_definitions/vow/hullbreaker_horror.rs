pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 8),
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::optional_modes(&[
            SpellMode {
                text: "Choose no modes.",
                targets: TargetPlan::NONE,
                program: &[],
            },
            SpellMode {
                text: "Return target spell you do not control to its owner’s hand.",
                targets: one(TargetRule::Spell {
                    controller: CastRelation::Opponent,
                    kinds: 0,
                    excluded: 0,
                }),
                program: &[Instruction::ReturnSpellToHand],
            },
            SpellMode {
                text: "Return target nonland permanent to its owner’s hand.",
                targets: one(TargetRule::NONLAND_PERMANENT),
                program: &[Instruction::RETURN_TO_HAND],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
