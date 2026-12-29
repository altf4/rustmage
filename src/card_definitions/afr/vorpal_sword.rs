const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(2, 0),
        StaticAbilityFragment::AttachmentKeywords(Keywords::DEATHTOUCH),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER),
        &[Instruction::LoseGame(PlayerSet::DamagedPlayer)],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black; 3])),
            &[Instruction::GrantSourceTriggerUntilEndOfTurn(0)],
        ),
        ActivatedAbility::equip(ManaCost::with_symbols(0, &[ChoiceColor::Black; 2])),
    ],
    static_groups: GROUPS,

    ..CardRules::EMPTY
};
