pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Cloak a card from your hand.",
                &[Instruction::CloakFromHand],
            ),
            SpellMode::untargeted(
                "Put a +1/+1 counter on each colorless creature you control.",
                &[Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::YOUR_CREATURES,
                    predicates: &[TargetPredicate::ColorCount(ColorCount::Exactly(0))],
                    effect: BattlefieldGroupEffect::AddCounters {
                        kind: CounterKind::PlusOne,
                        amount: AmountValue::Fixed(1),
                        remember: false,
                    },
                }],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
