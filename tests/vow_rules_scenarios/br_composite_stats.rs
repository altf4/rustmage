use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::ability_world::CharacteristicWorld, engine::*};

const SOLO: StatValue = StatValue::Not(&StatValue::OtherAttackingCreatureCount);
const GRANT: KeywordGrant = KeywordGrant {
    condition: Some(SOLO),
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: true,
        tokens: None,
        artifact: false,
    },
    source_only: true,
    own_turn: false,
    keywords: Keywords::CANT_BE_BLOCKED,
};
const CREATURE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(0, GRANT)],
    }],
    extras: &CardExtras {
        keyword_grants: &[GRANT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn an_attacking_source_is_unblockable_only_while_it_is_the_only_attacking_creature() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CREATURE)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let spirit = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut root, p, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut root, p.other(), "Bear Cub", Zone::Battlefield);
    let saved = root.snapshot();
    for pair in [false, true] {
        root.restore(&saved).unwrap();
        root.state.step = Step::Attackers;
        root.state.pending = Pending::Attackers;
        act(&mut root, Action::Attack { card: spirit });
        if pair {
            act(&mut root, Action::Attack { card: other });
        }
        act(&mut root, Action::FinishAttackers);
        assert_eq!(
            root.stat_value(SOLO, root.object_ref(spirit), p),
            i128::from(!pair)
        );
        act(&mut root, Action::Pass);
        act(&mut root, Action::Pass);
        let block = Action::Block {
            blocker,
            attacker: spirit,
        };
        assert_eq!(root.legal_actions().contains(&block), pair);
        if pair {
            act(&mut root, block);
        } else {
            reject(&mut root, block);
        }
    }
}

struct Projection<'a> {
    game: &'a Game,
    attackers: &'a [CardId],
}
impl CharacteristicWorld for Projection<'_> {
    fn game(&self) -> &Game {
        self.game
    }
    fn object(&self, id: CardId) -> &Object {
        &self.game.state.objects[id as usize]
    }
    fn life(&self, p: Player) -> i128 {
        self.game.state.players[p.index()].life
    }
    fn attacking(&self, id: CardId) -> bool {
        self.attackers.contains(&id)
    }
    fn creatures_died(&self) -> u64 {
        3
    }
    fn gained_life(&self, p: Player) -> bool {
        p == Player::P0
    }
    fn card_left_graveyard(&self, p: Player) -> bool {
        p == Player::P0
    }
}

#[test]
fn every_composite_reads_the_same_projected_attackers_deaths_and_player_history() {
    const SUM: StatValue = StatValue::Sum(&[
        StatValue::OtherAttackingCreatureCount,
        StatValue::CreaturesDiedThisTurn,
        StatValue::LifeGainOccurredThisTurn,
        StatValue::CardLeftGraveyardThisTurn,
    ]);
    const HALF: StatValue = StatValue::GroupsOf {
        value: &SUM,
        size: std::num::NonZeroU16::new(2).unwrap(),
    };
    const ODD: StatValue = StatValue::Parity {
        value: &HALF,
        odd: true,
    };
    const AT_LEAST: StatValue = StatValue::AtLeast {
        value: &HALF,
        minimum: 3,
    };
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let kindred = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    assert!(g.has_subtype(kindred, "Bear"));
    assert_eq!(g.object_view(kindred).kinds & 1, 0);
    let grave = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let source = g.object_ref(source);
    let saved = g.snapshot();
    let attackers = [source.card, bear, kindred, grave];
    let world = Projection {
        game: &g,
        attackers: &attackers,
    };
    for (expr, expected) in [
        (StatValue::OtherAttackingCreatureCount, 1),
        (StatValue::AttackingCreatures, 2),
        (StatValue::AllAttackingCreatures, 2),
        (StatValue::AttackingSubtype("Bear"), 2),
        (StatValue::AllAttackingSubtype("Bear"), 2),
        (StatValue::CreaturesDiedThisTurn, 3),
        (StatValue::LifeGainOccurredThisTurn, 1),
        (StatValue::CardLeftGraveyardThisTurn, 1),
        (SUM, 6),
        (HALF, 3),
        (ODD, 1),
        (AT_LEAST, 1),
        (SOLO, 0),
    ] {
        assert_eq!(
            g.stat_value_in_world(&world, expr, source, p),
            expected,
            "{expr:?}"
        );
    }
    assert_eq!(g.stat_value_in_world(&world, SUM, source, p.other()), 4);
    assert_eq!(g.stat_value(SUM, source, p), 0);
    assert_eq!(g.stat_value(SOLO, source, p), 1);
    assert_eq!(g.snapshot(), saved);
}
