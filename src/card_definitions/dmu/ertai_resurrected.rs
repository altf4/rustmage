pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::optional_modes(&[
            SpellMode {
                text: "Choose no mode.",
                targets: TargetPlan::NONE,
                program: &[],
            },
            SpellMode {
                text: "Counter target spell, activated ability, or triggered ability. Its controller draws a card.",
                targets: one(TargetRule::Union(&[TargetRule::SPELL, TargetRule::ABILITY])),
                program: &[
                    Instruction::Counter,
                    Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(1)),
                ],
            },
            SpellMode {
                text: "Destroy another target creature or planeswalker. Its controller draws a card.",
                targets: one(TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    other: true,
                    ..ObjectTarget::ANY
                })),
                program: &[
                    Instruction::DESTROY,
                    Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(1)),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
