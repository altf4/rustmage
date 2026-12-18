//! An ability applying to a group uses the current controller and creature types.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GROUP: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        first_layer: AbilityLayer::Rule,
        line: 0,
        fragments: &[StaticAbilityFragment::ControlledSubtypesBlockedOnlyByGroup(
            &["Giant", "Bear"],
        )],
    }],
    ..CardRules::EMPTY
};
#[test]
fn only_group_members_can_block_the_controllers_matching_attackers() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GROUP)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let member = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let outsider = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let defender = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let elf = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let changeling = put(&mut g, p.other(), "Barkform Harvester", Zone::Battlefield);
    for attacker in [provider, member, outsider] {
        assert_eq!(g.can_block_pair(elf, attacker), attacker == outsider);
        assert!(g.can_block_pair(defender, attacker));
        assert!(g.can_block_pair(changeling, attacker));
    }
    let mut reversed = g.clone();
    reversed.state.active = p.other();
    assert!(reversed.can_block_pair(outsider, defender));
    let mut suppressed = g.clone();
    let aura = put(&mut suppressed, p, "Witness Protection", Zone::Hand);
    cast(&mut suppressed, aura, Some(Target::Card(provider)));
    settle(&mut suppressed);
    assert!(suppressed.can_block_pair(elf, member));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: member });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(
        &mut g,
        Action::Block {
            blocker: elf,
            attacker: member,
        },
    );
    branch(
        &mut g,
        Action::Block {
            blocker: changeling,
            attacker: member,
        },
    );
}
const RANDOM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardRandomRememberCount(PlayerSet::Controller, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn discard_receipts_wait_for_a_real_discard_and_its_replacement() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &RANDOM)]);
    let p = Player::P0;
    for with_card in [false, true] {
        let mut g = scenario(p);
        put(&mut g, p.other(), "Rest in Peace", Zone::Battlefield);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        let discard = with_card.then(|| put(&mut g, p, "Progenitus", Zone::Hand));
        for _ in 0..3 {
            put(&mut g, p, "Forest", Zone::Library);
        }
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
        if let Some(card) = discard {
            assert!(g.observe(p.other()).zone_replacement_choice.is_none());
            for effect in [
                ZoneReplacementKind::Exile,
                ZoneReplacementKind::RevealShuffle,
            ] {
                let mut child = g.clone();
                branch(&mut child, Action::ChooseZoneReplacement { effect });
                settle(&mut child);
                assert_eq!(child.state.players[p.index()].cards_discarded_this_turn, 1);
                assert_eq!(child.state.players[p.index()].cards_drawn_this_turn, 2);
                if effect == ZoneReplacementKind::Exile {
                    assert_eq!(child.object_view(card).zone, Zone::Exile);
                }
            }
        } else {
            assert!(matches!(g.state.pending, Pending::Priority));
            assert_eq!(g.state.players[p.index()].cards_discarded_this_turn, 0);
        }
    }
}
