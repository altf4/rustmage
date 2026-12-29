pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::scry(1), Instruction::draw(1)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CountUnion(&[
                    CountFilter::controlled(PLANESWALKER_KIND),
                    CountFilter {
                        subtype: Some("Cleric"),
                        ..CountFilter::controlled(CREATURE_KIND)
                    },
                    CountFilter {
                        subtype: Some("Druid"),
                        ..CountFilter::controlled(CREATURE_KIND)
                    },
                    CountFilter {
                        subtype: Some("Shaman"),
                        ..CountFilter::controlled(CREATURE_KIND)
                    },
                    CountFilter {
                        subtype: Some("Warlock"),
                        ..CountFilter::controlled(CREATURE_KIND)
                    },
                    CountFilter {
                        subtype: Some("Wizard"),
                        ..CountFilter::controlled(CREATURE_KIND)
                    },
                ])),
                minimum: 1,
                skip: 1,
            },
            Instruction::CopyCapturedSpell {
                count: SpellCopyCount::Fixed(1),
                retarget: false,
                modification: CapturedSpellModification::None,
            },
        ],
    }],
    ..CardRules::EMPTY
};
