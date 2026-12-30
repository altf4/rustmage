pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    keywords: Keywords::LIFELINK.union(Keywords::MENACE),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
