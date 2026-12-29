// Divide the frozen land count at announcement, retaining each target's share.
const PROTECTION: Keywords = Keywords::PROTECTION_WHITE.union(Keywords::PROTECTION_BLACK);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            usize::MAX,
            TargetRule::opposing_permanent(CREATURE_KIND | PLANESWALKER_KIND),
        ),
        program: &[Instruction::DamageDivided {
            total: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
            remember_creatures: false,
        }],
    }],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::FLYING.union(PROTECTION),
    ..CardRules::EMPTY
};
