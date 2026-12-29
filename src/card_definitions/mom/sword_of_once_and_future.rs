const PROTECTION: Keywords = Keywords::PROTECTION_BLUE.union(Keywords::PROTECTION_BLACK);

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: true,
    once_per_turn: false,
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
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::surveil(2),
            Instruction::CastOneGraveyardFreeThenExile {
                players: PlayerSet::Controller,
                spell_kinds: INSTANT_OR_SORCERY,
                maximum_mana_value: 2,
            },
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
