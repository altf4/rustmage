const PROTECTION: Keywords = Keywords::PROTECTION_BLUE.union(Keywords::PROTECTION_BLACK);

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachmentKeywords(PROTECTION),
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::surveil(2),
            Instruction::CastOneGraveyardFreeThenExile {
                players: PlayerSet::Controller,
                spell_kinds: INSTANT_OR_SORCERY,
                maximum_mana_value: 2,
            },
        ],
    )],
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(generic(2)),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::Equip(EquipMode::Standard)],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
