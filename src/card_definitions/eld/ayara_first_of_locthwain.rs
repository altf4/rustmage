pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::CreatureWithColor(ChoiceColor::Black),
        )),
        &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[CostMatch::Color(ChoiceColor::Black)],
                },
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::TAP
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
