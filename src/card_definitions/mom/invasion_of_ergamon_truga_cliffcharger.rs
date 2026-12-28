pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
            Instruction::discard_up_to_draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
