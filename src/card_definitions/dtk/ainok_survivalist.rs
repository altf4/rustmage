pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: ARTIFACT_KIND | ENCHANTMENT_KIND,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[Instruction::DESTROY],
    }],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Green]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
