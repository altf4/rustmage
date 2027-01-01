pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Green, ChoiceColor::Blue]),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
