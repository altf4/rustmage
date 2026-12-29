pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: PERMANENT_KINDS,
            nonland: true,
            max_mana: 2,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
