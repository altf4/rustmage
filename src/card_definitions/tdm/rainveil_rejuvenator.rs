// Source-audited direct typed definition; see the paired provenance record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::mill(PlayerSet::Controller, 3),
    ])],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::SourcePower { color: 4 },
    )])],
    ..CardRules::EMPTY
};
