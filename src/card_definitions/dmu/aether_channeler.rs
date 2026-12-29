pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Create a 1/1 white Bird creature token with flying.",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card::from_catalogue_id(5237), 1)],
            },
            SpellMode {
                text: "Return another target nonland permanent to its owner's hand.",
                targets: one(TargetRule::Object(ObjectTarget {
                    other: true,
                    nonland: true,
                    ..ObjectTarget::ANY
                })),
                program: &[Instruction::RETURN_TO_HAND],
            },
            SpellMode {
                text: "Draw a card.",
                targets: TargetPlan::NONE,
                program: &[Instruction::draw(1)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
