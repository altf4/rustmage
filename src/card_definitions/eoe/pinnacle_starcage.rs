// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileBattlefieldUntilSourceLeaves {
            filters: &[BattlefieldFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                max_mana: 2,
                ..BattlefieldFilter::ANY
            }],
        },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::White; 2])),
        &[
            Instruction::LinkedExileToGraveyardTokens { token: Card(5309) },
            Instruction::SacrificeSource,
        ],
    )],
    ..CardRules::EMPTY
};
