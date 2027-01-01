use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const ATTACKER: CardRules = opener(1, 5);
    const BLOCKER: CardRules = opener(2, 5);
    const PREVENT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::PreventOpposingDamageAndMayDealToTargetThisTurn],
        ),
        ..CardRules::EMPTY
    };
    for accept in [false, true] {
        let mut t = Deal::new(&["Grizzly Bears", "Defiant Strike"])
            .other(&["Bear Cub"])
            .rules("Grizzly Bears", &ATTACKER)
            .rules("Bear Cub", &BLOCKER)
            .rules("Defiant Strike", &PREVENT)
            .start(audit);
        let attacker = t.id("Grizzly Bears");
        let blocker = t.id("Bear Cub");
        let spell = t.id("Defiant Strike");
        t.cast("Defiant Strike", Some(Target::Card(blocker)));
        t.pass();
        t.until(K::Attackers);
        t.act(Action::Attack { card: attacker });
        t.act(Action::FinishAttackers);
        t.until(K::Blockers);
        t.act(Action::Block { blocker, attacker });
        t.act(Action::FinishBlockers);
        t.pass();
        if t.kind() == K::Damage {
            t.first(K::Damage);
        }
        assert_eq!(t.kind(), K::Replacement);
        let view = t.game().observe(P0).replacement_choice.unwrap();
        assert_eq!(view.kind, "OptionalPreventionDamage");
        let event = view.damage.unwrap();
        assert_eq!(event.source.object, spell);
        assert_eq!(event.target, Target::Card(blocker));
        assert_eq!(event.amount, 2);
        assert!(!event.combat);
        t.reject(Action::Pass);
        t.act(Action::ChooseOptional { accept });
        assert_eq!(t.game().object_view(attacker).damage, 0);
        assert_eq!(
            t.game().object_view(blocker).damage,
            if accept { 3 } else { 1 }
        );
        assert_eq!(t.kind(), K::Priority);
    }
}
