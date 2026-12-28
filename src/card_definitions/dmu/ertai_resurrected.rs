pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Choose no mode.",
                targets: TargetPlan::NONE,
                program: &[],
            },
            SpellMode {
                text: "Counter target spell, activated ability, or triggered ability. Its controller draws a card.",
                targets: one(TargetRule::Union(&[TargetRule::Spell, TargetRule::Ability])),
                program: &[
                    Instruction::Counter,
                    Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(1)),
                ],
            },
            SpellMode {
                text: "Destroy another target creature or planeswalker. Its controller draws a card.",
                targets: one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1 | 64,
                    relation: -1,
                    other: true,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
                program: &[
                    Instruction::Destroy,
                    Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(1)),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
