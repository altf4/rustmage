//! Shared engine behavior used by blue and multicolor Core Set 2019 cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

const OPPONENT_HIT: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamageToOpponent,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDraw { skip: 2 },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Discard(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

const CREATURE_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[Instruction::PermanentsDealPowerDamage {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            exclude_source: false,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exact_source_observes_combat_and_noncombat_damage_only_to_its_opponent() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &OPPONENT_HIT),
        (Card::Shock, &CREATURE_DAMAGE),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut base = scenario(player);
        let bear = spawn(&mut base, player, Card::GrizzlyBears, Zone::Battlefield);
        let giant = put(&mut base, opponent, "Hill Giant", Zone::Battlefield);
        let spell = spawn(&mut base, player, Card::Shock, Zone::Hand);

        for target in [Target::Player(player), Target::Card(giant)] {
            let mut excluded = base.clone();
            cast(&mut excluded, spell, Some(target));
            pass_pair(&mut excluded);
            assert!(excluded.state.stack.is_empty());
        }

        let mut prevented = base.clone();
        put(&mut prevented, opponent, "The Wanderer", Zone::Battlefield);
        cast(&mut prevented, spell, Some(Target::Player(opponent)));
        pass_pair(&mut prevented);
        assert!(prevented.state.stack.is_empty());
        assert_eq!(prevented.state.players[opponent.index()].life, 20);

        let mut noncombat = base.clone();
        cast(&mut noncombat, spell, Some(Target::Player(opponent)));
        pass_pair(&mut noncombat);
        assert_eq!(noncombat.state.stack.len(), 1);
        let packet = noncombat.state.stack.last().unwrap();
        let hit = packet.damage_event.unwrap();
        assert_eq!(hit.dealer, Some(noncombat.object_ref(bear)));
        assert_eq!(hit.player, opponent);
        assert_eq!(hit.amount, 2);
        assert!(!hit.combat);
        pass_pair(&mut noncombat);
        act(&mut noncombat, Action::ChooseOptional { accept: true });
        choose(&mut noncombat, |action| {
            matches!(action, Action::Discard { .. })
        });
        assert_eq!(
            noncombat.state.players[player.index()].cards_drawn_this_turn,
            1
        );

        base.state.step = Step::Attackers;
        base.state.pending = Pending::Attackers;
        act(&mut base, Action::Attack { card: bear });
        act(&mut base, Action::FinishAttackers);
        pass_pair(&mut base);
        act(&mut base, Action::FinishBlockers);
        pass_pair(&mut base);
        let combat_hit = base.state.stack.last().unwrap().damage_event.unwrap();
        assert_eq!(combat_hit.dealer, Some(base.object_ref(bear)));
        assert_eq!(combat_hit.player, opponent);
        assert!(combat_hit.combat);
        pass_pair(&mut base);
        act(&mut base, Action::ChooseOptional { accept: false });
        assert_eq!(base.state.players[player.index()].cards_drawn_this_turn, 0);
    }
}
