pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::may(3),
            Instruction::RememberCount(AmountValue::TargetPermanentManaValue(0)),
            Instruction::RETURN_TO_HAND,
            Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardLegendary,
                filter: SacrificeFilter::ANY,
            }),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::White, ChoiceColor::Blue],
            ))
        },
        &[Instruction::draw(2)],
    )],
    ..CardRules::EMPTY
};
