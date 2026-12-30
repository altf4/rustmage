// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Black, ChoiceColor::Red],
        )),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::IfSpectaclePaid {
            paid: true,
            skip: 3,
        },
        Instruction::discard_hand(PlayerSet::Controller),
        Instruction::draw(3),
        Instruction::Skip(2),
        Instruction::discard(1),
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
