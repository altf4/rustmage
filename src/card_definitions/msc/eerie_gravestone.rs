pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            .with_self_sacrifice(),
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::may_recover_milled(MilledFilter::Kinds(CREATURE_KIND)),
        ],
    )],
    ..CardRules::EMPTY
};
