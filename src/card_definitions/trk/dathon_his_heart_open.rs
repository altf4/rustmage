// Oracle and official Star Trek release notes; XMage has no pinned set-table class.
const OUR_ENCHANTMENT: TargetPlan = one(TargetRule::your_permanent(ENCHANTMENT_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Enchantment,
            ordinal: None,
        },
        &[
            Instruction::draw(1),
            Instruction::IfEventObjectSubtype {
                subtype: "Saga",
                skip: 1,
            },
            Instruction::damage_players(PlayerSet::Opponent, 2),
        ],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(2)),
            OUR_ENCHANTMENT,
            &[Instruction::ChooseTargetExistingCounterKindToPut],
        )
    }],
    ..CardRules::EMPTY
};
