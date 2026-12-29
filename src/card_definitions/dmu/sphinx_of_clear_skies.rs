pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::NONE,
            program: &[Instruction::OpponentPartitionsRevealedLibraryPiles(
                AmountValue::Stat(StatValue::ControllerDomain),
            )],
        },
    ],
    ..CardRules::EMPTY
};
