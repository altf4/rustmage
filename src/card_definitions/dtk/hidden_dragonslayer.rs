pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(2, &[ChoiceColor::White]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },

    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::PowerAtLeast(4),
        }),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
