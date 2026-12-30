// Direct typed behavior from complete pinned Oracle and XMage sources.
const GRAVEYARD: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::CastFromGraveyardWithLifeDuringOwnTurn {
            filter: CastFilter::InstantSorcery,
            life: 1,
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GRAVEYARD,
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileControllerGraveyard),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        &[Instruction::SacrificeSource],
    )],
    ..CardRules::EMPTY
};
