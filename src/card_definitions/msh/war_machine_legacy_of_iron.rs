// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::SourcePower,
            power: 1,
            toughness: 0,
        }],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
