pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FirstSpellKindOrOtherCreatureType {
            kinds: INSTANT_OR_SORCERY,
            subtype: "Otter",
        },
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::may(2),
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::COPY_SPELL,
        ],
    }],
    ..CardRules::EMPTY
};
