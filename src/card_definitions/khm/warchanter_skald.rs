pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfBecomesTapped,
            guard: StepGuard::SourceEnchantedOrEquipped,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(9300),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
