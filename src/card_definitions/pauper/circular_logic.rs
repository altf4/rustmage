pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterUnlessPay {
            amount: AmountValue::Stat(StatValue::GRAVEYARD_CARDS),
            subject: CounterSubject::Targets,
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Madness,
        targets: TargetPlan::NONE,
        program: &[Instruction::OfferMadnessCast(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 0,
        })],
    }],
    ..CardRules::EMPTY
};
