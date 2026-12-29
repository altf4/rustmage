// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter::ARTIFACT,
            }),
            ..ActivationCost::mana_and_tap(generic(2))
        },
        one(TargetRule::Any),
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::damage_amount(AmountValue::SourcePower),
        ],
    )],
    ..CardRules::EMPTY
};
