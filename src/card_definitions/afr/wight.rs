pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DamagedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tapped_tokens(Card::from_catalogue_id(5258), 1),
            Instruction::ExileEventGraveyardCard,
        ],
    }],
    entry: EntryTapped::Always,

    ..CardRules::EMPTY
};
