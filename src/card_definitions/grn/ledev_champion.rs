// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::TapAnyUntappedPermanents,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(0),
            optional_skip: None,
        },
        Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::RememberedCount,
            power: 1,
            toughness: 1,
        },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            3,
            &[ChoiceColor::White, ChoiceColor::Green],
        )),
        &[Instruction::create_tokens(Card::from_catalogue_id(6078), 1)],
    )],
    ..CardRules::EMPTY
};
