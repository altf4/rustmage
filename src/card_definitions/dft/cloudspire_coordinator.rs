// The global entry history includes qualifying permanents that entered before this source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(2)])],
    activated: &[ActivatedAbility::tap(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card(5422),
        amount: AmountValue::Stat(StatValue::MountOrVehicleEntriesThisTurn),
        tapped: false,
    }])],
    ..CardRules::EMPTY
};
