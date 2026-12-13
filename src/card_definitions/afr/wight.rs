pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DamagedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5258),
                amount: 1,
                tapped: true,
            },
            Instruction::ExileEventGraveyardCard,
        ],
    }],
    entry: EntryTapped::Always,

    ..CardRules::EMPTY
};
