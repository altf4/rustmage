pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },

    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::spell(INSTANT_KIND | SORCERY_KIND)),
        program: &[Instruction::Counter],
    }],
    ..CardRules::EMPTY
};
