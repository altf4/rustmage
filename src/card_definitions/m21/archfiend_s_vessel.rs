pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersFromOrCastFromYourGraveyard,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileBattlefieldSourceOrSkip(1),
            Instruction::CreateTokens {
                token: Card(9837),
                amount: 1,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
