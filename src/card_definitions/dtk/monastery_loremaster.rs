pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::Blue]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
