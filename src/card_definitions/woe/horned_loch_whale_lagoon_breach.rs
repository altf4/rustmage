// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLASH,
    entry: EntryTapped::OpponentsTurn,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
    }],
    extras: &CardExtras {
        adventure_spell: Some(Card(5555)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
