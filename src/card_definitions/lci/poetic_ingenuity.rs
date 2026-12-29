// The attack batch captures the actual Dinosaur count before any leave combat.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::attack_with(1, AttackerFilter::Subtype("Dinosaur")),
            &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(5302),
                amount: AmountValue::DeclaredAttackerCount,
                tapped: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Artifact,
                ordinal: None,
            }),
            &[Instruction::create_tokens(Card::from_catalogue_id(5570), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
