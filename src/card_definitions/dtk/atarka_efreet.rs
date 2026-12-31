pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(1)],
    }],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(2, &[ChoiceColor::Red]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
