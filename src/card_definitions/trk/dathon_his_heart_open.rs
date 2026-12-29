// Oracle and official Star Trek release notes; XMage has no pinned set-table class.
const OUR_ENCHANTMENT: TargetPlan = one(TargetRule::your_permanent(ENCHANTMENT_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Enchantment,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::draw(1),
            Instruction::IfEventObjectSubtype {
                subtype: "Saga",
                skip: 1,
            },
            Instruction::damage_players(PlayerSet::Opponent, 2),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: OUR_ENCHANTMENT,
        program: &[Instruction::ChooseTargetExistingCounterKindToPut],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
