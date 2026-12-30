// Full pinned Oracle/XMage: contribution bonus is as-though power, not a stat boost.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CREW_SADDLE_PLUS_TWO,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    ..CardRules::EMPTY
};
