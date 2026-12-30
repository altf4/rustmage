pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Blue],
    ))],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::Ability {
            controller: CastRelation::Opponent,
            triggered_only: false,
        }),
        program: &[Instruction::Counter],
    }],
    ..CardRules::EMPTY
};
