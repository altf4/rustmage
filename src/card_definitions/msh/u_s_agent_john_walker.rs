// Creation always happens; attachment follows every resulting exact token.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::CreateEquipmentForSource {
            token: Card::MshSturdyShieldToken,
            amount: 1,
        },
    ])],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
