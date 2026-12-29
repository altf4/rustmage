// Oracle and official TRK release notes reviewed; the pinned XMage class is absent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::exile_and_play_through_next_turn(1),
    ])],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
            },
            &[Instruction::CreateSourceCopyWithDelayedSacrifice],
        )
    }],
    ..CardRules::EMPTY
};
