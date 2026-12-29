// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5278),
        1,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveCreatureCounter(CounterKind::PlusOne),
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
