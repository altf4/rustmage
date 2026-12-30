const BONUS: Stats = Stats {
    power: 1,
    toughness: 1,
};
const GRANTED: Keywords = Keywords::TRAMPLE.union(Keywords::LIFELINK);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS),
            StaticAbilityFragment::AttachmentKeywords(GRANTED),
        ],
    }],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Opponent,
                    kinds: 0,
                },
                BattlefieldGroupEffect::RemoveKeywords(
                    Keywords::HEXPROOF_ABILITIES.union(Keywords::INDESTRUCTIBLE),
                ),
            )],
        ),
        ActivatedAbility::equip(generic(2)),
    ],
    ..CardRules::EMPTY
};
