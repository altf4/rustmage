const BONUS: Stats = Stats {
    power: 2,
    toughness: 2,
};
const PROTECTION: Keywords = Keywords::PROTECTION_RED.union(Keywords::PROTECTION_GREEN);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS),
            StaticAbilityFragment::AttachmentKeywords(PROTECTION),
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::exile_and_play_this_turn(2),
            Instruction::AdditionalLandPlays(AmountValue::Fixed(1)),
        ],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
