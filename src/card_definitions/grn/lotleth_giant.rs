const GRAVEYARD_CREATURES: StatValue =
    StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            GRAVEYARD_CREATURES,
        ))],
    }],
    ..CardRules::EMPTY
};
