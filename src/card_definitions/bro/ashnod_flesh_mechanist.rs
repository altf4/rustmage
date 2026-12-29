pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 1),
        Instruction::create_tapped_tokens(Card(6972), 1),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(generic(5))
        },
        &[Instruction::create_tapped_tokens(Card(6974), 1)],
    )],
    ..CardRules::EMPTY
};
