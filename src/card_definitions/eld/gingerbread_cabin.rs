const FOOD: Card = Card::from_catalogue_id(5246);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtypeCount {
        subtype: "Forest",
        minimum: 3,
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersUntapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: FOOD,
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
