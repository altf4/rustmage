pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardOneReflexiveManaValueMatching {
                kinds: INSTANT_OR_SORCERY,
                ability: 0,
            },
            Instruction::draw(1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::opposing_permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        program: &[Instruction::damage_amount(
            AmountValue::DiscardedCardManaValue,
        )],
    }],
    ..CardRules::EMPTY
};
