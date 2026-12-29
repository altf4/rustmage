pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may(1),
                Instruction::mill(PlayerSet::Controller, 2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::OncePerTurn(&TriggerCondition::InterveningIf {
                guard: StepGuard::YourTurn,
                event: &TriggerCondition::CreatureCardsEnterYourGraveyard,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5249), 1)],
        },
    ],
    ..CardRules::EMPTY
};
