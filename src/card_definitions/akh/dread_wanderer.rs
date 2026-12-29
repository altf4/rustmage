// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::HandSizeEither(0, 1),
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
            &[Instruction::ReturnSource(ReturnSpec::OWNER.tapped())],
        )
    }],
    ..CardRules::EMPTY
};
