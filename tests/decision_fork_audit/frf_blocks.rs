use super::*;
pub(super) fn exercise(audit: &mut Audit) {
    const RULE: CardRules = spell(&[Instruction::RequireAndChooseOpposingBlocksThisTurn]);
    const BODY: CardRules = opener(2, 2);
    const TAXED: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SourceCombatDeclarationTax(1)],
        }],
        ..BODY
    };
    for pay in [false, true] {
        let mut t = Deal::new(&["Opt", "Grizzly Bears"])
            .other(&[STARTER, "Bear Cub", "Hill Giant"])
            .rules("Opt", &RULE)
            .rules("Grizzly Bears", &BODY)
            .rules("Bear Cub", &BODY)
            .rules("Hill Giant", &TAXED)
            .start(audit);
        t.resolve("Opt");
        t.until(K::Attackers);
        let attacker = t.id("Grizzly Bears");
        let free = t.id("Bear Cub");
        t.act(Action::Attack { card: attacker });
        t.act(Action::FinishAttackers);
        t.until(K::Blockers);
        assert_eq!(t.game().actor(), Some(P0));
        t.act(Action::Block {
            blocker: free,
            attacker,
        });
        assert!(t.game().observe(P1).blocks.is_empty());
        t.act(Action::Block {
            blocker: t.id("Hill Giant"),
            attacker,
        });
        t.act(Action::FinishBlockers);
        assert_eq!(t.game().actor(), Some(P1));
        if pay {
            t.pick(|a| matches!(a, Action::ActivateMana { .. }));
            t.pick(|a| matches!(a, Action::PayBlockCost { .. }));
            assert_eq!(t.game().state.blocks.len(), 2);
        } else {
            t.act(Action::AbortBlockPayment);
            assert_eq!(t.game().actor(), Some(P0));
            assert!(t.game().observe(P0).blocks.is_empty());
            t.act(Action::Block {
                blocker: free,
                attacker,
            });
            t.act(Action::FinishBlockers);
            assert_eq!(t.game().state.blocks.len(), 1);
        }
    }
}
