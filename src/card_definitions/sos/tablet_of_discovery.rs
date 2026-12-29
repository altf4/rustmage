// Whole-card typed Oracle behavior; full XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Controller, 1),
        Instruction::GrantMilledPlay,
    ])],
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Red, 2),
            quality: &ManaQuality::restricted(ManaRestriction::InstantSorcery),
        })]),
    ],
    ..CardRules::EMPTY
};
