pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEATHTOUCH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledFaceDownCreatureActivation(
            0,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Blue, ChoiceColor::Black],
        )),
        &[
            Instruction::TurnSourceFaceUpOrExile,
            Instruction::CastRememberedExileFree,
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledSubtypes(&["Assassin"]),
            combat_only: true,
            opponent_only: true,
            one_or_more: false,
        },
        &[Instruction::CloakLibraryTop(PlayerSet::DamagedPlayer)],
    )],
    ..CardRules::EMPTY
};
