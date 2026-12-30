pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            &[Instruction::CreateSizedToken {
                token: Card::from_catalogue_id(10086),
                size: AmountValue::CastSpellManaValue,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfCycled,
            &[Instruction::CreateSizedToken {
                token: Card::from_catalogue_id(10086),
                size: AmountValue::ChosenX,
            }],
        ),
    ],
    activated: &[ActivatedAbility::cycling_with(
        ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
        &[Instruction::ActivationX, Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
